#!/bin/sh
# Install the latest hippo-mem release:
#   curl -fsSL https://raw.githubusercontent.com/Kaiz3n-M/hippo-mem/main/install.sh | sh
# Options (environment): HIPPO_VERSION=v0.26.0, HIPPO_INSTALL_DIR=~/.local/bin
set -eu

REPO=Kaiz3n-M/hippo-mem
BIN_DIR=${HIPPO_INSTALL_DIR:-$HOME/.local/bin}

case "$(uname -s)-$(uname -m)" in
  Darwin-arm64) target=aarch64-apple-darwin ;;
  Darwin-x86_64) target=x86_64-apple-darwin ;;
  Linux-x86_64) target=x86_64-unknown-linux-gnu ;;
  Linux-aarch64 | Linux-arm64) target=aarch64-unknown-linux-gnu ;;
  *)
    echo "hippo-mem: no prebuilt binary for $(uname -s) $(uname -m)." >&2
    echo "hippo-mem: build it instead: cargo install --git https://github.com/$REPO" >&2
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
[ -n "$tag" ] || { echo "hippo-mem: could not find the latest release" >&2; exit 1; }

# Up to 0.25 this was called hippo, its files too.
case "$tag" in
  v0.[0-9].* | v0.1[0-9].* | v0.2[0-5].*)
    echo "hippo-mem: $tag is from before the new name; for that one see https://github.com/$REPO/releases/tag/$tag" >&2
    exit 1
    ;;
esac
name="hippo-mem-$tag-$target"
url="https://github.com/$REPO/releases/download/$tag/$name.tar.gz"

echo "hippo-mem: downloading $tag for $target"
get "$url" -o "$tmp/hippo-mem.tar.gz" ||
  { echo "hippo-mem: the download failed; GitHub may have trouble, try again in a minute" >&2; exit 1; }
get "$url.sha256" -o "$tmp/hippo-mem.sha256" ||
  { echo "hippo-mem: could not get the checksum, not installing; try again in a minute" >&2; exit 1; }
expected=$(cut -d ' ' -f 1 "$tmp/hippo-mem.sha256")
if command -v sha256sum >/dev/null 2>&1; then
  actual=$(sha256sum "$tmp/hippo-mem.tar.gz" | cut -d ' ' -f 1)
else
  actual=$(shasum -a 256 "$tmp/hippo-mem.tar.gz" | cut -d ' ' -f 1)
fi
[ -n "$expected" ] && [ "$expected" = "$actual" ] ||
  { echo "hippo-mem: checksum mismatch, not installing" >&2; exit 1; }
echo "hippo-mem: checksum verified"

tar xzf "$tmp/hippo-mem.tar.gz" -C "$tmp"
mkdir -p "$BIN_DIR"
install -m 755 "$tmp/$name/hippo-mem" "$BIN_DIR/hippo-mem"
echo "hippo-mem: installed $BIN_DIR/hippo-mem"

# This tool's own `hippo` from before the new name: agents still run it by its
# full path, so it becomes a link until setup has run again. Another tool's
# `hippo` (hippo-memory's says only a number) is left alone.
old="$BIN_DIR/hippo"
if [ -f "$old" ] && [ ! -L "$old" ]; then
  case "$("$old" --version 2>/dev/null </dev/null || true)" in
    "hippo 0."*)
      ln -s hippo-mem "$old.new.$$" && mv -f "$old.new.$$" "$old"
      echo "hippo-mem: $old is now a link to it. Run hippo-mem setup again for each agent you use,"
      echo "hippo-mem: then you can delete the link. Your memories stay where they are."
      ;;
  esac
fi

case ":$PATH:" in
  *":$BIN_DIR:"*) ;;
  *) echo "hippo-mem: add $BIN_DIR to your PATH, e.g. echo 'export PATH=\"$BIN_DIR:\$PATH\"' >> ~/.zshrc" ;;
esac
echo
echo "Next: hippo-mem setup claude-code     (or codex, gemini, cursor, copilot, vscode, zed, claude-desktop)"
