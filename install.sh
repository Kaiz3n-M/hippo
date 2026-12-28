#!/bin/sh
# Install the latest hippo release:
#   curl -fsSL https://raw.githubusercontent.com/Kaiz3n-M/hippo/main/install.sh | sh
# Options (environment): HIPPO_VERSION=v0.26.0, HIPPO_INSTALL_DIR=~/.local/bin
set -eu

REPO=Kaiz3n-M/hippo
BIN_DIR=${HIPPO_INSTALL_DIR:-$HOME/.local/bin}

case "$(uname -s)-$(uname -m)" in
  Darwin-arm64) target=aarch64-apple-darwin ;;
  Darwin-x86_64) target=x86_64-apple-darwin ;;
  Linux-x86_64) target=x86_64-unknown-linux-gnu ;;
  Linux-aarch64 | Linux-arm64) target=aarch64-unknown-linux-gnu ;;
  *)
    echo "hippo: no prebuilt binary for $(uname -s) $(uname -m)." >&2
    echo "hippo: build it instead: cargo install --git https://github.com/$REPO" >&2
    exit 1
    ;;
esac

# GitHub's download server fails now and then for a few seconds (503). Not with
# curl's --retry: over HTTP/2 that error can arrive as "receive failed" (56),
# which curl does not try again.
get() {
  for wait in 1 2 4 8 0; do
    if curl -fsSL "$@" 2>"$tmp/error"; then return 0; fi
    sleep "$wait"
  done
  cat "$tmp/error" >&2
  return 1
}
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

# The releases page redirects to the latest tag. (GitHub's API says it too, but
# allows only 60 requests an hour per IP address, which a shared one uses up.)
tag=${HIPPO_VERSION:-$(get -I -o /dev/null -w '%{url_effective}' "https://github.com/$REPO/releases/latest" |
  sed -n 's|.*/releases/tag/\(v[^/?#]*\)$|\1|p')}
[ -n "$tag" ] || { echo "hippo: could not find the latest release" >&2; exit 1; }

name="hippo-$tag-$target"
url="https://github.com/$REPO/releases/download/$tag/$name.tar.gz"

echo "hippo: downloading $tag for $target"
get "$url" -o "$tmp/hippo.tar.gz" ||
  { echo "hippo: the download failed; GitHub may have trouble, try again in a minute" >&2; exit 1; }
get "$url.sha256" -o "$tmp/hippo.sha256" ||
  { echo "hippo: could not get the checksum, not installing; try again in a minute" >&2; exit 1; }
expected=$(cut -d ' ' -f 1 "$tmp/hippo.sha256")
if command -v sha256sum >/dev/null 2>&1; then
  actual=$(sha256sum "$tmp/hippo.tar.gz" | cut -d ' ' -f 1)
else
  actual=$(shasum -a 256 "$tmp/hippo.tar.gz" | cut -d ' ' -f 1)
fi
[ -n "$expected" ] && [ "$expected" = "$actual" ] ||
  { echo "hippo: checksum mismatch, not installing" >&2; exit 1; }
echo "hippo: checksum verified"

tar xzf "$tmp/hippo.tar.gz" -C "$tmp"
mkdir -p "$BIN_DIR"
install -m 755 "$tmp/$name/hippo" "$BIN_DIR/hippo"
echo "hippo: installed $BIN_DIR/hippo"

case ":$PATH:" in
  *":$BIN_DIR:"*) ;;
  *) echo "hippo: add $BIN_DIR to your PATH, e.g. echo 'export PATH=\"$BIN_DIR:\$PATH\"' >> ~/.zshrc" ;;
esac
echo
echo "Next: hippo setup claude-code     (or codex, gemini, cursor, copilot, vscode, zed, claude-desktop)"
