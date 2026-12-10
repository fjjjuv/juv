#!/bin/sh
# Compile l'installateur Inno — la version est lue dans Cargo.toml
# ([workspace.package] version = source unique de vérité, propagée
# par /DJuvVersion). Usage : sh installer/build_iss.sh
set -e
cd "$(dirname "$0")/.."
VER=$(grep -m1 '^version' Cargo.toml | grep -o '[0-9.]*')
[ -n "$VER" ] || { echo "version introuvable dans Cargo.toml" >&2; exit 1; }
ISCC="${ISCC:-/c/Program Files (x86)/Inno Setup 6/ISCC.exe}"
[ -x "$ISCC" ] || ISCC='C:\Program Files (x86)\Inno Setup 6\ISCC.exe'
echo "[iss] JuvVersion=$VER"
MSYS_NO_PATHCONV=1 "$ISCC" "/DJuvVersion=$VER" installer/juv.iss
