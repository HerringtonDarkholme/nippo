#!/bin/sh
# Create a nippo project from templates/starter, ready to render.
#
#   curl -fsSL https://raw.githubusercontent.com/HerringtonDarkholme/nippo/main/install.sh | sh -s my-video
#
# It checks the prerequisites, copies the starter into ./my-video and
# fetches the newest nippo release into my-video/.nippo, which the project
# depends on. There it builds nippo's native renderer for this machine,
# unless the release already holds one for it. Run from a nippo checkout
# (sh path/to/nippo/install.sh my-video), the project depends on the
# checkout instead, and the renderer is built there if it is missing.
#
# Environment:
#   NIPPO_VERSION       release tag to use, for example v0.1.0 (default: newest)
#   NIPPO_BUILD_NATIVE  1 to build the renderer even when one is present
set -eu

repo="HerringtonDarkholme/nippo"
name="${1:-my-video}"

say() { printf '%s\n' "$*"; }
fail() { printf 'nippo install: %s\n' "$*" >&2; exit 1; }

command -v hd >/dev/null 2>&1 || fail "hd is not on PATH; install it with:
  curl -fsSL https://raw.githubusercontent.com/HerringtonDarkholme/hd-lang/main/install.sh | sh"
command -v git >/dev/null 2>&1 || fail "git is not on PATH; install git first"
if ! command -v ffmpeg >/dev/null 2>&1 || ! command -v ffprobe >/dev/null 2>&1; then
  say "warning: ffmpeg or ffprobe is not on PATH; stills work, but movies and footage need them"
fi
[ ! -e "$name" ] || fail "$name already exists"

# The target hd loads the renderer for, and the library's file name there.
triple=""
if command -v rustc >/dev/null 2>&1; then
  triple=$(rustc -vV | sed -n 's/^host: //p')
fi
if [ -z "$triple" ]; then
  case "$(uname -s)/$(uname -m)" in
    Darwin/arm64) triple=aarch64-apple-darwin ;;
    Darwin/x86_64) triple=x86_64-apple-darwin ;;
    Linux/x86_64) triple=x86_64-unknown-linux-gnu ;;
    Linux/aarch64 | Linux/arm64) triple=aarch64-unknown-linux-gnu ;;
    *) fail "cannot tell this machine's target; install Rust (https://rustup.rs) and run again" ;;
  esac
fi
case "$triple" in
  *-apple-*) library=libhd_motion.dylib ;;
  *-windows-*) library=hd_motion.dll ;;
  *) library=libhd_motion.so ;;
esac

# A checkout: the folder this script is in, when it holds the template.
here=""
case "$0" in
  */install.sh) here=$(cd "$(dirname "$0")" && pwd) ;;
esac

if [ -n "$here" ] && [ -f "$here/templates/starter/hd.toml" ]; then
  nippo="$here"
  cp -R "$nippo/templates/starter" "$name"
else
  version="${NIPPO_VERSION:-}"
  if [ -z "$version" ]; then
    version=$(git ls-remote --tags --refs "https://github.com/$repo" 'v*' |
      sed 's#.*refs/tags/##' | sort -V | tail -n 1)
    [ -n "$version" ] || fail "$repo has no release yet"
  fi
  say "fetching nippo $version"
  tmp=$(mktemp -d)
  trap 'rm -rf "$tmp"' EXIT
  git -c advice.detachedHead=false clone --quiet --depth 1 --branch "$version" \
    "https://github.com/$repo" "$tmp/nippo" || fail "cannot fetch $repo at $version"
  rm -rf "$tmp/nippo/.git"
  cp -R "$tmp/nippo/templates/starter" "$name"
  mv "$tmp/nippo" "$name/.nippo"
  nippo="$(cd "$name/.nippo" && pwd)"
fi

# The renderer: built here, once, unless this machine's is already present.
built="$nippo/native/$triple/$library"
if [ ! -f "$built" ] || [ "${NIPPO_BUILD_NATIVE:-0}" = "1" ]; then
  command -v cargo >/dev/null 2>&1 || fail "nippo's renderer must be built for $triple, which needs Rust; install it from https://rustup.rs and run again"
  say "building nippo's renderer for $triple (a few minutes)"
  # hd build writes native/include/nippo.h, the header the renderer's
  # function tables are compiled against.
  (cd "$nippo" && hd build >/dev/null) || fail "hd build failed in $nippo"
  (cd "$nippo/native/provider" && cargo build --release --quiet) ||
    fail "building the renderer failed; see the errors above"
  mkdir -p "$nippo/native/$triple"
  cp "$nippo/native/provider/target/release/$library" "$built"
  # Cargo's build folder is hundreds of megabytes; a project's copy keeps
  # only the library. A checkout keeps it, for quick rebuilds.
  if [ "$nippo" != "$here" ]; then
    rm -rf "$nippo/native/provider/target"
  fi
fi

cd "$name"
# The template depends on the nippo around it; point it at this one.
hd remove nippo >/dev/null
if [ "$nippo" = "$here" ]; then
  hd add "$nippo" >/dev/null || fail "hd add $nippo failed in $name"
else
  hd add ./.nippo >/dev/null || fail "hd add ./.nippo failed in $name"
fi
git init --quiet 2>/dev/null || true
say "checking $name"
hd test >/dev/null || fail "the starter's tests fail in $name; run hd test there to see why"

say "
created $name. Render the video:

  cd $name
  hd run --release -- render hello --out hello.mp4

and edit src/hello.hd to make it yours."
