#!/bin/sh
# release.sh — pipeline release complet, UNE SEULE commande :
#   gardes → builds (win + musl x2) → Inno → tar.gz/run/deb →
#   tag+push → release GitHub → 9 assets → gist latest.json →
#   reinstalle la machine. Idempotent : re-lancable, ce qui
#   existe deja est saute/remplace proprement.
#
# Prerequis : version bumpée dans Cargo.toml, working tree propre
# et synchronise avec origin/master ; Inno Setup 6 ; rustup cibles
# musl x2 ; credential-manager avec un PAT (scopes repo+gist) ;
# python 3 sur le PATH (parsing JSON de l'API uniquement).
#
# Usage : sh installer/release.sh [notes.md]
#   notes.md optionnel = corps de la release (defaut : JOURNAL.md).
set -eu
cd "$(dirname "$0")/.."
VER=$(grep -m1 '^version' Cargo.toml | grep -o '[0-9.]*')
echo "== release v$VER =="

CARGO="$USERPROFILE/.cargo/bin/cargo.exe"
LLD="$("$USERPROFILE/.cargo/bin/rustc.exe" --print sysroot)/lib/rustlib/x86_64-pc-windows-gnu/bin/rust-lld.exe"
COMPAT="$USERPROFILE/.juvsdk/compat"
API="https://api.github.com/repos/fjjjuv/juv"
GIST="https://api.github.com/gists/c4f857b160531867ff54364cb45ce685"
TOKEN=$(printf 'protocol=https\nhost=github.com\n\n' | git credential fill \
    | grep '^password=' | cut -d= -f2)
[ -n "$TOKEN" ] || { echo "!! pas de token git (credential-manager)"; exit 1; }
J() { python -c "import json,sys; d=json.loads(sys.stdin.buffer.read().decode('utf-8')); print($1)"; }

# -- gardes : rien de perdu, rien d'oublié ------------------------------------
[ -z "$(git status --porcelain)" ] || { echo "!! tree sale — commit/push d'abord"; exit 1; }
[ "$(git rev-parse HEAD)" = "$(git rev-parse origin/master)" ] \
    || { echo "!! HEAD != origin/master — push d'abord"; exit 1; }

# -- 1. builds ---------------------------------------------------------------
echo "-- build windows"
"$CARGO" build --release --bin juv
for T in x86_64-unknown-linux-musl aarch64-unknown-linux-musl; do
    echo "-- build $T"
    RUSTFLAGS="-C linker=$LLD -C linker-flavor=ld.lld -L $COMPAT" \
        "$CARGO" build --release --target "$T" --bin juv
done

# -- 2. installateurs ---------------------------------------------------------
echo "-- inno setup"
sh installer/build_iss.sh > /tmp/iss.log 2>&1 || { tail -8 /tmp/iss.log; exit 1; }
for A in x86_64 aarch64; do
    W=$(mktemp -d)
    cp "target/$A-unknown-linux-musl/release/juv" "$W/juv"
    cp LICENSE README.md README_FR.md WIKI.md WIKI_FR.md "$W/"
    tar -czf "dist/juv-$VER-linux-$A.tar.gz" -C "$W" \
        juv LICENSE README.md README_FR.md WIKI.md WIKI_FR.md
    rm -rf "$W"
done
sh installer/mk_run.sh target/x86_64-unknown-linux-musl/release/juv x86_64
sh installer/mk_run.sh target/aarch64-unknown-linux-musl/release/juv aarch64
sh installer/mk_deb.sh target/x86_64-unknown-linux-musl/release/juv amd64
sh installer/mk_deb.sh target/aarch64-unknown-linux-musl/release/juv arm64

# -- 3. tag + release GitHub --------------------------------------------------
# Badge "Verified" : il suit le COMMIT tagge — seuls les commits produits
# cote GitHub (merge de PR via API/web UI) sont signes par la cle web-flow
# B5690EEEBB952194. Un `git tag` pousse depuis un commit local ne l'est
# jamais. Donc : branche release/v$VER + notes (docs/releases/v$VER.md)
# -> PR -> merge API (commit signe) -> tag sur le merge.
if ! git rev-parse "v$VER" >/dev/null 2>&1; then
    git fetch -q origin master
    HEAD_SHA=$(git rev-parse origin/master)
    curl -sf -X POST -H "Authorization: token $TOKEN" "$API/git/refs" \
        -d "{\"ref\":\"refs/heads/release/v$VER\",\"sha\":\"$HEAD_SHA\"}" \
        > /dev/null || true
    B64=$(python -c "import base64,sys; sys.stdout.write(base64.b64encode(open(sys.argv[1],'rb').read()).decode())" "${1:-JOURNAL.md}")
    python -c "import json,sys; sys.stdout.buffer.write(json.dumps({'message':'release: notes v$VER','content':'$B64','branch':'release/v$VER'}).encode('utf-8'))" > /tmp/juvbr.json
    curl -sf -X PUT -H "Authorization: token $TOKEN" \
        "$API/contents/docs/releases/v$VER.md" -d @/tmp/juvbr.json \
        | J "d['commit']['sha'][:10]" | xargs echo "  notes commit →"
    PRN=$(curl -sf -X POST -H "Authorization: token $TOKEN" "$API/pulls" \
        -d "{\"title\":\"release: v$VER\",\"head\":\"release/v$VER\",\"base\":\"master\",\"body\":\"Automated release PR — the merge commit is GitHub-signed so the release tag shows Verified.\n\nPR automatique de release — le merge est signe par GitHub, le tag affiche Verified.\"}" \
        | J "d['number']")
    MERGE_SHA=""
    for i in 1 2 3 4 5 6; do
        MERGE_SHA=$(curl -sf -X PUT -H "Authorization: token $TOKEN" \
            "$API/pulls/$PRN/merge" \
            -d '{"merge_method":"merge","commit_title":"release: v'$VER' (#'"$PRN"')"}' \
            | J "d.get('sha','')" || true)
        [ -n "$MERGE_SHA" ] && break
        sleep 5
    done
    [ -n "$MERGE_SHA" ] || { echo "!! merge PR #$PRN impossible"; exit 1; }
    curl -sf -X DELETE -H "Authorization: token $TOKEN" \
        "$API/git/refs/heads/release/v$VER" > /dev/null || true
    git fetch -q origin master && git merge -q --ff-only origin/master
    git tag -a "v$VER" -m "v$VER" "$MERGE_SHA" && git push origin "v$VER"
fi
RID=$(curl -sf -H "Authorization: token $TOKEN" "$API/releases/tags/v$VER" \
    | J "d.get('id','')" || true)
if [ -z "$RID" ]; then
    echo "-- creation release v$VER"
    python -c "import json,sys; b=open(sys.argv[1],encoding='utf-8').read() if len(sys.argv)>1 and sys.argv[1] else 'Voir JOURNAL.md'; sys.stdout.buffer.write(json.dumps({'tag_name':'v$VER','name':'Juv v$VER','body':b},ensure_ascii=False).encode('utf-8'))" ${1:-} > /tmp/juvrel.json
    RID=$(curl -sf -X POST -H "Authorization: token $TOKEN" \
        -H 'Accept: application/vnd.github+json' "$API/releases" \
        -d @/tmp/juvrel.json | J "d['id']")
fi
UPLOAD="https://uploads.github.com/repos/fjjjuv/juv/releases/$RID/assets"

put() { # put <fichier> <nom-asset> [content-type] — remplace si existe
    f="$1"; n="$2"; ct="${3:-application/octet-stream}"
    aid=$(curl -sf -H "Authorization: token $TOKEN" "$API/releases/$RID/assets?per_page=100" \
        | J "next((a['id'] for a in d if a['name']=='$n'),'')" || true)
    [ -n "$aid" ] && curl -sf -X DELETE -H "Authorization: token $TOKEN" \
        "$API/releases/assets/$aid" > /dev/null
    curl -sf -X POST -H "Authorization: token $TOKEN" -H "Content-Type: $ct" \
        --data-binary "@$f" "$UPLOAD?name=$n" | J "d.get('state','ERR')" \
        | xargs echo "  asset $n →"
}
put "dist/Juv-Setup-$VER.exe" "Juv-Setup-$VER.exe"
put "target/release/juv.exe" "juv.exe"
for A in x86_64 aarch64; do
    put "dist/juv-$VER-linux-$A.run" "juv-$VER-linux-$A.run"
    put "dist/juv-$VER-linux-$A.tar.gz" "juv-$VER-linux-$A.tar.gz"
done
put "dist/juv_${VER}_amd64.deb" "juv_${VER}_amd64.deb"
put "dist/juv_${VER}_arm64.deb" "juv_${VER}_arm64.deb"
put "installer/install.sh" "install.sh" "text/x-shellscript"

# -- 4. gist latest.json (canal `juv update`) ---------------------------------
echo "-- gist latest.json → $VER"
python -c "import json; i=json.dumps({'version':'$VER','exe':'https://github.com/fjjjuv/juv/releases/latest/download/juv.exe','setup':'https://github.com/fjjjuv/juv/releases/latest/download/Juv-Setup-$VER.exe'}); print(json.dumps({'files':{'latest.json':{'content':i}}}))" > /tmp/juvgist.json
curl -sf -X PATCH -H "Authorization: token $TOKEN" "$GIST" -d @/tmp/juvgist.json > /dev/null

# -- 5. reinstalle la machine locale ------------------------------------------
DEST="$LOCALAPPDATA/Programs/Juv"
if [ -d "$DEST" ]; then
    cp -f target/release/juv.exe "$DEST/juv.exe"
    "$DEST/juv.exe" version && "$DEST/juv.exe" ide || true
fi
echo "== v$VER publiée : https://github.com/fjjjuv/juv/releases/tag/v$VER"
echo "   (macOS .pkg/.tar.gz : workflow release-packages sur le tag)"
