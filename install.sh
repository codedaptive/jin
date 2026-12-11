#!/bin/sh
#
# ccjin installer.
#
# Downloads a prebuilt ccjin from GitHub Releases, verifies it, and places it on
# your PATH. No Rust toolchain and no clone required.
#
#   curl -fsSL https://raw.githubusercontent.com/codedaptive/jin/main/install.sh | sh
#
# Upgrade:   re-run the curl command.
# Uninstall: curl -fsSL https://raw.githubusercontent.com/codedaptive/jin/main/install.sh | sh -s -- --uninstall
#
# Environment:
#   CCJIN_VERSION      release tag to install (default: latest)
#   CCJIN_INSTALL_DIR  binary location   (default: ~/.ccjin/bin)
#   CCJIN_BIN_DIR      PATH link dir     (default: ~/.local/bin)
set -eu

REPO="${CCJIN_REPO:-codedaptive/jin}"

# macOS: the binary must be signed by an Apple-issued certificate of Codedaptive's
# team (G94X5T5GK7, the Developer ID Application identity release.yml signs with).
# Gatekeeper alone accepts any notarized publisher; this pins ours.
MACOS_CODESIGN_REQUIREMENT="${CCJIN_MACOS_CODESIGN_REQUIREMENT:-anchor apple generic and certificate leaf[subject.OU] = \"G94X5T5GK7\"}"
INSTALL_DIR="${CCJIN_INSTALL_DIR:-$HOME/.ccjin/bin}"
BIN_DIR="${CCJIN_BIN_DIR:-$HOME/.local/bin}"

if [ "${1:-}" = "--uninstall" ]; then
  # Remove only what install placed: the binary, the folder if that leaves it
  # empty, and the PATH link if it points into the install folder.
  if [ -L "$BIN_DIR/ccjin" ] && [ "$(readlink "$BIN_DIR/ccjin")" = "$INSTALL_DIR/ccjin" ]; then
    rm -f "$BIN_DIR/ccjin"
  fi
  rm -f "$INSTALL_DIR/ccjin"
  rmdir "$INSTALL_DIR" 2>/dev/null || true
  if [ "$INSTALL_DIR" = "$HOME/.ccjin/bin" ]; then
    rmdir "$HOME/.ccjin" 2>/dev/null || true
  fi
  echo "ccjin removed ($INSTALL_DIR/ccjin and its link in $BIN_DIR); other files were left."
  exit 0
fi

# 1. Detect the platform: the asset is ccjin-<version>-<os>-<arch>.tar.gz.
os="$(uname -s)"
arch="$(uname -m)"
case "$os" in
  Darwin) os="macos" ;;
  Linux)  os="linux" ;;
  *) echo "ccjin: unsupported OS '$os'. On Windows use install.ps1." >&2; exit 1 ;;
esac
case "$arch" in
  arm64|aarch64) arch="arm64" ;;
  x86_64|amd64)  arch="x86_64" ;;
  *) echo "ccjin: unsupported architecture '$arch'." >&2; exit 1 ;;
esac
target="${os}-${arch}"

sha256_file() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | awk '{print $1}'
  elif command -v shasum >/dev/null 2>&1; then
    shasum -a 256 "$1" | awk '{print $1}'
  else
    echo "ccjin: sha256sum or shasum is required to verify the download." >&2
    exit 1
  fi
}

verify_checksum() {
  file="$1"; checksums_file="$2"; asset_name="$3"
  expected="$(awk -v name="$asset_name" '$2 == name { print $1; found=1; exit } END { if (!found) exit 1 }' "$checksums_file")" \
    || { echo "ccjin: no checksum for $asset_name in checksums.txt." >&2; exit 1; }
  actual="$(sha256_file "$file")"
  if [ "$actual" != "$expected" ]; then
    echo "ccjin: checksum mismatch for $asset_name." >&2
    echo "  expected: $expected" >&2
    echo "  actual:   $actual" >&2
    exit 1
  fi
}

fetch_minisign() {
  ms_base="https://github.com/jedisct1/minisign/releases/download/0.12"
  if [ "$os" = "macos" ]; then
    ms_file="minisign-0.12-macos.zip"
    ms_sha="89000b19535765f9cffc65a65d64a820f433ef6db8020667f7570e06bf6aac63"
  else
    ms_file="minisign-0.12-linux.tar.gz"
    ms_sha="9a599b48ba6eb7b1e80f12f36b94ceca7c00b7a5173c95c3efc88d9822957e73"
  fi
  mkdir -p "$1/minisign-bin" || return 1
  curl -fsSL "$ms_base/$ms_file" -o "$1/$ms_file" || return 1
  ms_got="$(sha256_file "$1/$ms_file")"
  if [ "$ms_got" != "$ms_sha" ]; then
    echo "ccjin: minisign archive sha256 mismatch (expected $ms_sha, got $ms_got)." >&2
    return 1
  fi
  if [ "$os" = "macos" ]; then
    unzip -q -o "$1/$ms_file" minisign -d "$1/minisign-bin" || return 1
    ms_bin="$1/minisign-bin/minisign"
  else
    tar -xzf "$1/$ms_file" -C "$1/minisign-bin" || return 1
    if [ "$arch" = "arm64" ]; then ms_dir="aarch64"; else ms_dir="x86_64"; fi
    ms_bin="$1/minisign-bin/minisign-linux/$ms_dir/minisign"
  fi
  [ -f "$ms_bin" ] || return 1
  chmod 0755 "$ms_bin" || return 1
  printf '%s\n' "$ms_bin"
}

verify_minisign() {
  checksums_file="$1"; sig_file="$2"; pub_key_file="$3"
  minisign_cmd="minisign"
  if ! command -v minisign >/dev/null 2>&1; then
    echo "  minisign not found; fetching a pinned copy..."
    minisign_cmd="$(fetch_minisign "$tmp")" || minisign_cmd=""
  fi
  if [ -z "$minisign_cmd" ]; then
    echo "ccjin: minisign is needed to check the release signature; it was not found and could not be fetched." >&2
    echo "  Debian/Ubuntu:  apt-get install minisign" >&2
    echo "  Arch:           pacman -S minisign" >&2
    echo "  Fedora:         dnf install minisign" >&2
    echo "  Homebrew (any): brew install minisign" >&2
    exit 1
  fi
  "$minisign_cmd" -V -p "$pub_key_file" -m "$checksums_file" -x "$sig_file" \
    || { echo "ccjin: signature verification FAILED for checksums.txt; do not proceed." >&2; exit 1; }
}

# 2. Resolve the version: the releases/latest web redirect (no API limit), then the API.
version="${CCJIN_VERSION:-}"
if [ -z "$version" ]; then
  version="$(curl -fsSLI -o /dev/null -w '%{url_effective}' "https://github.com/$REPO/releases/latest" \
    | sed -n 's#.*/releases/tag/##p' | tr -d '\r')"
fi
if [ -z "$version" ]; then
  version="$(curl -fsSL "https://api.github.com/repos/$REPO/releases/latest" \
    | sed -n 's/.*"tag_name": *"\([^"]*\)".*/\1/p' | head -n1)"
fi
[ -n "$version" ] || { echo "ccjin: could not resolve the latest version; set CCJIN_VERSION (for example v0.5.0)." >&2; exit 1; }
case "$version" in
  v*) ;;
  *) version="v$version" ;;
esac

# 3. Download the archive, checksums.txt and its signature; verify before extracting.
asset="ccjin-${version}-${target}.tar.gz"
base="https://github.com/$REPO/releases/download/$version"
echo "Installing ccjin $version ($target)..."
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
curl -fsSL "$base/$asset" -o "$tmp/ccjin.tar.gz" || { echo "ccjin: download failed: $base/$asset" >&2; exit 1; }
curl -fsSL "$base/checksums.txt" -o "$tmp/checksums.txt" || { echo "ccjin: download failed: $base/checksums.txt" >&2; exit 1; }
curl -fsSL "$base/checksums.txt.minisig" -o "$tmp/checksums.txt.minisig" \
  || { echo "ccjin: download failed: $base/checksums.txt.minisig" >&2; exit 1; }

verify_checksum "$tmp/ccjin.tar.gz" "$tmp/checksums.txt" "$asset"

# The public key is embedded: under `curl | sh` there is no repository to read it from.
# Key ID: BC4D1E6ABCB5B788 (same as distribution/minisign.pub).
_pub_key="$tmp/minisign.pub"
printf 'untrusted comment: minisign public key BC4D1E6ABCB5B788\nRWSIt7W8ah5NvMXMLQ3+T2flXrQ+J6xoDxDrL62I+8iEkR04YIAlXa12\n' \
  > "$_pub_key"
verify_minisign "$tmp/checksums.txt" "$tmp/checksums.txt.minisig" "$_pub_key"

# Refuse any archive member that is absolute or climbs out with '..'.
members_list="$tmp/members.txt"
tar -tzf "$tmp/ccjin.tar.gz" > "$members_list"
while IFS= read -r member; do
  case "$member" in
    /*|..|../*|*/..|*/../*) echo "ccjin: archive rejected: unsafe member path '$member'." >&2; exit 1 ;;
  esac
done < "$members_list"
tar -xzf "$tmp/ccjin.tar.gz" -C "$tmp"
[ -f "$tmp/ccjin" ] || { echo "ccjin: the archive did not contain the ccjin binary." >&2; exit 1; }

# macOS: the signature, the pinned publisher and Gatekeeper, before placing it.
if [ "$os" = "macos" ]; then
  codesign --verify --deep --strict --requirement "=$MACOS_CODESIGN_REQUIREMENT" "$tmp/ccjin" \
    || { echo "ccjin: codesign verification failed (signature or signer identity)." >&2; exit 1; }
  spctl --assess --type open --context context:primary-signature "$tmp/ccjin" \
    || { echo "ccjin: Gatekeeper assessment failed." >&2; exit 1; }
fi

# 4. Place the binary; link it onto PATH.
mkdir -p "$INSTALL_DIR" "$BIN_DIR"
install -m 0755 "$tmp/ccjin" "$INSTALL_DIR/ccjin"
ln -sf "$INSTALL_DIR/ccjin" "$BIN_DIR/ccjin"
echo "Installed  $INSTALL_DIR/ccjin"
echo "Linked     $BIN_DIR/ccjin"

case ":$PATH:" in
  *":$BIN_DIR:"*) ;;
  *)
    echo ""
    echo "$BIN_DIR is not on your PATH. Add it:"
    echo "  export PATH=\"$BIN_DIR:\$PATH\""
    ;;
esac

# A different ccjin earlier on PATH wins over the one just installed.
_winner=""
_saved_ifs="$IFS"
IFS=:
for _dir in $PATH; do
  [ -n "$_dir" ] || continue
  if [ -f "$_dir/ccjin" ] && [ -x "$_dir/ccjin" ]; then _winner="$_dir/ccjin"; break; fi
done
IFS="$_saved_ifs"
if [ -n "$_winner" ] && [ "$_winner" != "$BIN_DIR/ccjin" ]; then
  echo ""
  echo "WARNING: another ccjin on your PATH shadows this install: $_winner"
  echo "Remove it, or put $BIN_DIR first on your PATH."
fi

echo ""
"$INSTALL_DIR/ccjin" --version
echo "Next: in your git repository, run \`ccjin init\` (where a jin.toml is already committed: \`ccjin run\`)."
