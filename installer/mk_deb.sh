#!/bin/sh
# Fabrique un vrai .deb de juv (ar + tar — aucun outil Debian requis).
# Usage : sh installer/mk_deb.sh <juv> <amd64|arm64>
# .deb = archive ar { debian-binary, control.tar.gz, data.tar.gz }
set -eu

BIN="${1:?binaire juv}"
ARCH="${2:?amd64|arm64}"
VER=$(grep -m1 '^version' Cargo.toml | grep -o '[0-9.]*')
OUT="dist/juv_${VER}_${ARCH}.deb"
W="$(mktemp -d)"; trap 'rm -rf "$W"' EXIT

mkdir -p "$W/data/usr/local/bin" "$W/data/usr/local/share/juv" "$W/control"
cp "$BIN" "$W/data/usr/local/bin/juv"; chmod 755 "$W/data/usr/local/bin/juv"
for f in LICENSE README.md README_FR.md WIKI.md WIKI_FR.md; do
    [ -f "$f" ] && cp "$f" "$W/data/usr/local/share/juv/"
done
# Post-install : lien symbolique /usr/bin/juv -> /usr/local/bin/juv.
printf '#!/bin/sh\nln -sf /usr/local/bin/juv /usr/bin/juv\n' > "$W/control/postinst"
chmod 755 "$W/control/postinst"

cat > "$W/control/control" <<EOF
Package: juv
Version: $VER
Section: devel
Priority: optional
Architecture: $ARCH
Maintainer: fjjjuv <fjjjuv@users.noreply.github.com>
Depends:
Description: Juv — meta-langage causal (compilateur + runtime)
 Langage a executables auto-extractibles, builds mobile/desktop,
 zero dependance. https://github.com/fjjjuv/juv
EOF

tar -czf "$W/data.tar.gz" -C "$W/data" .
tar -czf "$W/control.tar.gz" -C "$W/control" .
printf '2.0\n' > "$W/debian-binary"
mkdir -p dist
ar rc "$OUT" "$W/debian-binary" "$W/control.tar.gz" "$W/data.tar.gz"
echo "→ $OUT ($(stat -c%s "$OUT" 2>/dev/null || wc -c < "$OUT") o)"
