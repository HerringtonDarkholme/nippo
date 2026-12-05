#!/bin/sh
# Create a nippo project from templates/starter, ready to render.
#
#   curl -fsSL https://raw.githubusercontent.com/HerringtonDarkholme/nippo/main/install.sh | sh -s my-video
#
# It checks the prerequisites, copies the starter of the newest nippo
# release into ./my-video, and makes the project depend on that release.
# Run from a nippo checkout (sh path/to/nippo/install.sh my-video), it uses
# the checkout instead, as a path dependency.
#
# Environment:
#   NIPPO_VERSION  release tag to use, for example v0.1.0 (default: newest)
set -eu

repo="HerringtonDarkholme/nippo"
name="${1:-my-video}"

say() { printf '%s\n' "$*"; }
fail() { printf 'nippo install: %s\n' "$*" >&2; exit 1; }

# nippo's renderer is built for macOS on Apple silicon only.
[ "$(uname -s)" = "Darwin" ] || fail "nippo runs on macOS on Apple silicon; this is $(uname -s)"
[ "$(uname -m)" = "arm64" ] || [ "$(sysctl -n hw.optional.arm64 2>/dev/null || echo 0)" = "1" ] ||
  fail "nippo runs on Apple silicon; this Mac is $(uname -m)"
command -v hd >/dev/null 2>&1 || fail "hd is not on PATH; install it with:
  curl -fsSL https://raw.githubusercontent.com/HerringtonDarkholme/hd-lang/main/install.sh | sh"
command -v git >/dev/null 2>&1 || fail "git is not on PATH; install the Xcode command line tools: xcode-select --install"
if ! command -v ffmpeg >/dev/null 2>&1; then
  say "warning: ffmpeg is not on PATH; stills work, but rendering a movie needs it: brew install ffmpeg"
fi
[ ! -e "$name" ] || fail "$name already exists"

# A checkout: the folder this script is in, when it holds the template.
here=""
case "$0" in
  */install.sh) here=$(cd "$(dirname "$0")" && pwd) ;;
esac

if [ -n "$here" ] && [ -f "$here/templates/starter/hd.toml" ]; then
  cp -R "$here/templates/starter" "$name"
  dependency="$here"
else
  version="${NIPPO_VERSION:-}"
  if [ -z "$version" ]; then
    version=$(git ls-remote --tags --refs "https://github.com/$repo" 'v*' |
      sed 's#.*refs/tags/##' | sort -V | tail -n 1)
    [ -n "$version" ] || fail "$repo has no release yet"
  fi
  tmp=$(mktemp -d)
  trap 'rm -rf "$tmp"' EXIT
  say "fetching the starter of nippo $version"
  git -c advice.detachedHead=false clone --quiet --depth 1 --branch "$version" "https://github.com/$repo" "$tmp/nippo" ||
    fail "cannot fetch $repo at $version"
  cp -R "$tmp/nippo/templates/starter" "$name"
  dependency="$repo@${version#v}"
fi

cd "$name"
# The template depends on the nippo around it; point it at the real one.
hd remove nippo >/dev/null
hd add "$dependency" >/dev/null || fail "hd add $dependency failed in $name"
git init --quiet 2>/dev/null || true
say "checking $name (the first time builds nippo)"
hd test >/dev/null || fail "the starter's tests fail in $name; run hd test there to see why"

say "
created $name. Render the video:

  cd $name
  hd run --release -- render hello --out hello.mp4

and edit src/hello.hd to make it yours."
