#!/bin/sh
# Install cjin from GitHub Releases. Pass --uninstall to remove it.
# CJIN_VERSION pins a tag. CJIN_INSTALL_DIR and CJIN_BIN_DIR set the binary and link directories.
set -eu
fail() { echo "cjin: $*" >&2; exit 1; }

REPO="${CJIN_REPO:-${CCJIN_REPO:-codedaptive/jin}}"
MACOS_CODESIGN_REQUIREMENT="${CCJIN_MACOS_CODESIGN_REQUIREMENT:-anchor apple generic and certificate leaf[subject.OU] = \"G94X5T5GK7\"}"
INSTALL_DIR="${CJIN_INSTALL_DIR:-${CCJIN_INSTALL_DIR:-$HOME/.cjin/bin}}"
BIN_DIR="${CJIN_BIN_DIR:-${CCJIN_BIN_DIR:-$HOME/.local/bin}}"
if [ "${1:-}" = "--uninstall" ]; then
  if [ -L "$BIN_DIR/cjin" ] && [ "$(readlink "$BIN_DIR/cjin")" = "$INSTALL_DIR/cjin" ]; then
    rm -f "$BIN_DIR/cjin"
  fi
  rm -f "$INSTALL_DIR/cjin"
  rmdir "$INSTALL_DIR" 2>/dev/null || true
  if [ "$INSTALL_DIR" = "$HOME/.cjin/bin" ]; then
    rmdir "$HOME/.cjin" 2>/dev/null || true
  fi
  echo "cjin removed ($INSTALL_DIR/cjin and its link in $BIN_DIR); other files were left."
  exit 0
fi

os="$(uname -s)"
arch="$(uname -m)"
case "$os" in
  Darwin) os="macos" ;;
  Linux)  os="linux" ;;
  *) echo "cjin: unsupported OS '$os'. On Windows use install.ps1." >&2; exit 1 ;;
esac
case "$arch" in
  arm64|aarch64) arch="arm64" ;;
  x86_64|amd64)  arch="x86_64" ;;
  *) echo "cjin: unsupported architecture '$arch'." >&2; exit 1 ;;
esac
if [ "$os" = "macos" ] && [ "$arch" = "x86_64" ] && [ "$(sysctl -n hw.optional.arm64 2>/dev/null)" = "1" ]; then
  arch="arm64"
fi
if [ "$os" = "macos" ] && [ "$arch" = "x86_64" ]; then
  echo "cjin: Intel Macs are not supported; cjin for macOS runs on Apple Silicon (arm64) only." >&2
  exit 1
fi
target="${os}-${arch}"

sha256_file() {
  if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1"
  elif command -v shasum >/dev/null 2>&1; then shasum -a 256 "$1"
  else fail "sha256sum or shasum is required to verify the download."
  fi
}

verify_checksum() {
  file="$1"; checksums_file="$2"; asset_name="$3"
  expected="$(awk -v name="$asset_name" '$2 == name { print $1; found=1; exit } END { if (!found) exit 1 }' "$checksums_file")" \
    || fail "no checksum for $asset_name in checksums.txt."
  actual="$(sha256_file "$file")"
  actual=${actual%% *}
  [ "$actual" = "$expected" ] || fail "checksum mismatch for $asset_name (expected $expected, got $actual)."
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
  ms_got="$(sha256_file "$1/$ms_file")" || return 1
  ms_got=${ms_got%% *}
  [ "$ms_got" = "$ms_sha" ] || fail "minisign archive sha256 mismatch (expected $ms_sha, got $ms_got)."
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
  minisign_cmd=minisign
  if ! command -v minisign >/dev/null 2>&1; then
    echo "  minisign not found; fetching a pinned copy..."
    minisign_cmd="$(fetch_minisign "$tmp")" || fail "cannot fetch minisign to check the release signature."
  fi
  "$minisign_cmd" -V -p "$pub_key_file" -m "$checksums_file" -x "$sig_file" \
    || fail "signature verification FAILED for checksums.txt; do not proceed."
}

version="${CJIN_VERSION:-${CCJIN_VERSION:-}}"
if [ -z "$version" ]; then
  version="$(curl -fsSLI -o /dev/null -w '%{url_effective}' "https://github.com/$REPO/releases/latest" \
    | sed -n 's#.*/releases/tag/##p' | tr -d '\r')"
fi
if [ -z "$version" ]; then
  version="$(curl -fsSL "https://api.github.com/repos/$REPO/releases/latest" \
    | sed -n 's/.*"tag_name": *"\([^"]*\)".*/\1/p' | head -n1)"
fi
[ -n "$version" ] || fail "could not resolve the latest version; set CJIN_VERSION (for example v2.0.0)."
case "$version" in v*) ;; *) version="v$version" ;; esac
printf '%s\n' "$version" | grep -Eq '^v[0-9]+(\.[0-9]+){2}(-[0-9A-Za-z.-]+)?$' || fail "invalid version: $version"
asset="cjin-${version}-${target}.tar.gz"
base="https://github.com/$REPO/releases/download/$version"
echo "Installing cjin $version ($target)..."
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
for name in "$asset" checksums.txt checksums.txt.minisig; do
  curl -fsSL "$base/$name" -o "$tmp/$name" || fail "download failed: $base/$name"
done
verify_checksum "$tmp/$asset" "$tmp/checksums.txt" "$asset"
_pub_key="$tmp/minisign.pub"
printf 'untrusted comment: minisign public key BC4D1E6ABCB5B788\nRWSIt7W8ah5NvMXMLQ3+T2flXrQ+J6xoDxDrL62I+8iEkR04YIAlXa12\n' \
  > "$_pub_key"
verify_minisign "$tmp/checksums.txt" "$tmp/checksums.txt.minisig" "$_pub_key"

members_list="$tmp/members.txt"
tar -tzf "$tmp/$asset" > "$members_list"
while IFS= read -r member; do
  case "$member" in
    /*|..|../*|*/..|*/../*) echo "cjin: archive rejected: unsafe member path '$member'." >&2; exit 1 ;;
  esac
done < "$members_list"
tar -xzf "$tmp/$asset" -C "$tmp"
[ -f "$tmp/cjin" ] || fail "the archive did not contain the cjin binary."
if [ "$os" = "macos" ]; then
  codesign --verify --deep --strict --requirement "=$MACOS_CODESIGN_REQUIREMENT" "$tmp/cjin" \
    || fail "codesign verification failed (signature or signer identity)."
  spctl --assess --type open --context context:primary-signature "$tmp/cjin" \
    || fail "Gatekeeper assessment failed."
fi

mkdir -p "$INSTALL_DIR" "$BIN_DIR"
install -m 0755 "$tmp/cjin" "$INSTALL_DIR/cjin"
ln -sf "$INSTALL_DIR/cjin" "$BIN_DIR/cjin"
echo "Installed  $INSTALL_DIR/cjin"
echo "Linked     $BIN_DIR/cjin"
case ":$PATH:" in
  *":$BIN_DIR:"*) ;;
  *) echo "Add $BIN_DIR to your PATH with export PATH=\"$BIN_DIR:\$PATH\"" ;;
esac
_winner="$(command -v cjin || true)"
if [ -n "$_winner" ] && [ "$_winner" != "$BIN_DIR/cjin" ]; then
  echo "WARNING: another cjin on your PATH shadows this install: $_winner"
  echo "Remove it, or put $BIN_DIR first on your PATH."
fi
"$INSTALL_DIR/cjin" --version
echo "Next, review jin.toml in a trusted repository and run cjin prove."
