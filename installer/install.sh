#!/bin/sh
# Juv — installateur POSIX (Linux + macOS), style rustup/deno.
#   sh install.sh            → installe depuis ./juv-<os>-<arch>.tar.gz ou
#                              télécharge la dernière release
#   curl -fsSL <url>/install.sh | sh   → idéalement (release publique)
# Pose `juv` dans ~/.local/bin et l'ajoute au PATH (profile/bashrc/zshrc).
set -eu

# Version : JUV_VERSION env → dernier tag via l'API → repli embarqué.
VER="${JUV_VERSION:-}"
if [ -z "$VER" ]; then
    VER=$(curl -fsSL ${GITHUB_TOKEN:+-H "Authorization: Bearer $GITHUB_TOKEN"} \
        "https://api.github.com/repos/fjjjuv/juv/releases/latest" 2>/dev/null \
        | grep -o '"tag_name": *"v[0-9.]*"' | grep -o '[0-9.]*' | head -1 || true)
fi
VER="${VER:-0.1.1}"
REPO="https://github.com/fjjjuv/juv"
DEST="${JUV_DEST:-$HOME/.local/bin}"

os() {  # linux | macos
    case "$(uname -s)" in
        Linux*)  echo linux ;;
        Darwin*) echo macos ;;
        *) echo "OS non supporté : $(uname -s)" >&2; exit 1 ;;
    esac
}
arch() { # x86_64 | aarch64
    case "$(uname -m)" in
        x86_64|amd64)   echo x86_64 ;;
        aarch64|arm64)  echo aarch64 ;;
        *) echo "Arch non supportée : $(uname -m)" >&2; exit 1 ;;
    esac
}

OS=$(os); ARCH=$(arch)
PKG="juv-${VER}-${OS}-${ARCH}.tar.gz"

say() { printf '  \033[36m%s\033[0m\n' "$*"; }

# 1) Récupère le tarball : local d'abord, sinon télécharge.
TARBALL=""
for f in "$PKG" "$(dirname "$0")/$PKG"; do
    [ -f "$f" ] && TARBALL="$f" && break
done
if [ -z "$TARBALL" ]; then
    say "Téléchargement de $PKG…"
    TARBALL="$(mktemp)/$PKG"; mkdir -p "$(dirname "$TARBALL")"
    curl -fsSL "$REPO/releases/download/v${VER}/$PKG" -o "$TARBALL"
fi

# 2) Extrait juv + docs dans DEST et ~/.local/share/juv.
mkdir -p "$DEST" "$HOME/.local/share/juv"
tar -xzf "$TARBALL" -C "$(dirname "$TARBALL")"
BASE="$(dirname "$TARBALL")"
install -m 755 "$BASE/juv" "$DEST/juv" 2>/dev/null || cp "$BASE/juv" "$DEST/juv"
[ -f "$BASE/LISEZMOI.md" ] && cp "$BASE"/*.md "$HOME/.local/share/juv/" 2>/dev/null || true

# 3) PATH : ajoute DEST aux profils courants (idempotent).
line="export PATH=\"$DEST:\$PATH\""
for rc in "$HOME/.profile" "$HOME/.bashrc" "$HOME/.zshrc"; do
    if [ -f "$rc" ] || [ "$rc" = "$HOME/.profile" ]; then
        touch "$rc"
        grep -qF "$DEST" "$rc" || printf '\n# Juv\n%s\n' "$line" >> "$rc"
    fi
done

say "Juv $VER installé → $DEST/juv"
"$DEST/juv" version || true
echo
echo "Ouvre un nouveau terminal (ou : export PATH=\"$DEST:\$PATH\")"
echo "puis : juv run fichier.juv"
