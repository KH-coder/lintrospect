#!/bin/sh
set -eu

repo="${LINTROSPECT_REPO:-KH-coder/lintrospect}"
version="${1:-${LINTROSPECT_VERSION:-latest}}"
install_dir="${LINTROSPECT_INSTALL_DIR:-$HOME/.local/bin}"

fail() {
  printf 'error: %s\n' "$*" >&2
  exit 1
}

os="$(uname -s)"
arch="$(uname -m)"

case "$os:$arch" in
  Linux:x86_64 | Linux:amd64)
    asset="lintrospect-linux-x86_64.tar.gz"
    ;;
  Darwin:x86_64)
    asset="lintrospect-macos-x86_64.tar.gz"
    ;;
  Darwin:arm64)
    asset="lintrospect-macos-aarch64.tar.gz"
    ;;
  *)
    fail "unsupported platform: $os $arch (prebuilt binaries support Linux x86_64, macOS x86_64, and macOS arm64)"
    ;;
esac

if [ -n "${LINTROSPECT_DOWNLOAD_BASE_URL:-}" ]; then
  base_url="${LINTROSPECT_DOWNLOAD_BASE_URL%/}"
elif [ "$version" = "latest" ]; then
  base_url="https://github.com/$repo/releases/latest/download"
else
  base_url="https://github.com/$repo/releases/download/$version"
fi

tmpdir="$(mktemp -d)"
trap 'rm -rf "$tmpdir"' EXIT HUP INT TERM

download() {
  if command -v curl >/dev/null 2>&1; then
    curl -fsSL "$1" -o "$2"
  elif command -v wget >/dev/null 2>&1; then
    wget -qO "$2" "$1"
  else
    fail "curl or wget is required"
  fi
}

download "$base_url/$asset" "$tmpdir/$asset" || fail "failed to download $base_url/$asset"
download "$base_url/SHA256SUMS.txt" "$tmpdir/SHA256SUMS.txt" || fail "failed to download $base_url/SHA256SUMS.txt"

expected="$(awk -v file="$asset" '
  {
    name = $2
    sub(/^\*/, "", name)
    if (name == file) {
      print $1
      exit
    }
  }
' "$tmpdir/SHA256SUMS.txt")"
[ -n "$expected" ] || fail "checksum for $asset not found in SHA256SUMS.txt"

if command -v sha256sum >/dev/null 2>&1; then
  actual="$(sha256sum "$tmpdir/$asset" | awk '{print $1}')"
elif command -v shasum >/dev/null 2>&1; then
  actual="$(shasum -a 256 "$tmpdir/$asset" | awk '{print $1}')"
else
  fail "sha256sum or shasum is required to verify the download"
fi
[ "$actual" = "$expected" ] || fail "checksum mismatch for $asset"

mkdir -p "$tmpdir/extract" "$install_dir"
tar -xzf "$tmpdir/$asset" -C "$tmpdir/extract"
[ -f "$tmpdir/extract/lintrospect" ] || fail "archive did not contain the lintrospect binary"
install -m 755 "$tmpdir/extract/lintrospect" "$install_dir/lintrospect"

printf 'Installed lintrospect to %s/lintrospect\n' "$install_dir"
case ":${PATH:-}:" in
  *":$install_dir:"*) ;;
  *)
    printf 'Add it to your PATH:\n  export PATH="%s:$PATH"\n' "$install_dir"
    ;;
esac
