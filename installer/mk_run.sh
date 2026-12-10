#!/bin/sh
# mk_run.sh <binaire-juv> <arch> — fabrique un installateur Linux
# auto-extractible `juv-<ver>-linux-<arch>.run` : en-tête POSIX +
# tar.gz embarqué. L'utilisateur tape `sh juv-*.run` ou l'exécute —
# équivalent « un seul fichier » de l'installeur Windows.
set -e
BIN="$1"; ARCH="${2:-x86_64}"
VER=$(grep -m1 '^version' Cargo.toml | grep -o '[0-9.]*')
OUT="dist/juv-${VER}-linux-${ARCH}.run"
mkdir -p dist

cat > "$OUT" <<'HDR'
#!/bin/sh
# Installateur auto-extractible Juv — lancer : sh juv-*.run
set -e
LINE=$(awk '/^__JUV_PAYLOAD__$/ { print NR + 1; exit }' "$0")
TMP=$(mktemp -d 2>/dev/null || echo "/tmp/juvrun.$$")
mkdir -p "$TMP"
tail -n +$LINE "$0" | tar xz -C "$TMP"
DEST="$HOME/.local/bin"
mkdir -p "$DEST"
cp "$TMP/juv" "$DEST/juv"
chmod +x "$DEST/juv"
rm -rf "$TMP"
echo "[ok] juv -> $DEST/juv"
for rc in "$HOME/.profile" "$HOME/.bashrc" "$HOME/.zshrc"; do
  [ -f "$rc" ] || continue
  grep -q '/.local/bin' "$rc" 2>/dev/null && continue
  echo 'export PATH="$HOME/.local/bin:$PATH"' >> "$rc"
  echo "[ok] PATH ajouté dans $(basename "$rc")"
done
command -v juv >/dev/null 2>&1 && juv version || \
  echo "Ouvrez un nouveau terminal — juv est dans $DEST"
exit 0
__JUV_PAYLOAD__
HDR
T=$(mktemp -d 2>/dev/null || echo "/tmp/juvrun.$$")
mkdir -p "$T"
cp "$BIN" "$T/juv"
tar cz -C "$T" juv >> "$OUT"
rm -rf "$T"
chmod +x "$OUT"
echo "[ok] $OUT ($(wc -c < "$OUT") octets)"
