#!/bin/sh
# Create a nippo project from nippo-starter, ready to render, on a platform
# without a prebuilt renderer: it builds one. On macOS and Linux,
# `hd new -t HerringtonDarkholme/nippo-starter` and `hd fetch` do this instead.
#
#   curl -fsSL https://raw.githubusercontent.com/HerringtonDarkholme/nippo/main/install.sh | sh -s my-video
#
# It checks the prerequisites, copies the starter into ./my-video and
# fetches the newest nippo release into my-video/.nippo, which the project
# depends on. nippo's native renderer comes from the release: its prebuilt
# download for this machine, checked against the release's SHA256SUMS.
# Only when there is none does it build the renderer there, which needs
# Rust. Run from a nippo checkout (sh path/to/nippo/install.sh my-video),
# the project depends on the checkout instead, and the renderer is built
# there if it is missing.
#
# Environment:
#   NIPPO_VERSION       release tag to use, for example v0.1.0 (default: newest)
#   NIPPO_BUILD_NATIVE  1 to build the renderer even when one is present
set -eu

repo="HerringtonDarkholme/nippo"
starter="HerringtonDarkholme/nippo-starter"
name="${1:-my-video}"

say() { printf '%s\n' "$*"; }
fail() { printf 'nippo install: %s\n' "$*" >&2; exit 1; }

command -v hd >/dev/null 2>&1 || fail "hd is not on PATH; install it with:
  curl -fsSL https://raw.githubusercontent.com/HerringtonDarkholme/hd-lang/main/install.sh | sh"
# The starter's hd.sum pins nippo's renderers, which hd reads from 0.0.10.
hd_version=$(hd --version 2>/dev/null | sed -n 's/^hd \([0-9][0-9.]*\).*/\1/p')
case "$hd_version" in
  0.0.[0-9]) fail "nippo needs hd 0.0.10 or later, and this is hd $hd_version; update it with:
  curl -fsSL https://raw.githubusercontent.com/HerringtonDarkholme/hd-lang/main/install.sh | sh" ;;
esac
command -v git >/dev/null 2>&1 || fail "git is not on PATH; install git first"
if ! command -v ffmpeg >/dev/null 2>&1 || ! command -v ffprobe >/dev/null 2>&1; then
  say "warning: ffmpeg or ffprobe is not on PATH; stills work, but movies and footage need them"
fi
[ ! -e "$name" ] || fail "$name already exists"

# A failed install leaves nothing behind: not the half-made project, not
# the download folder.
tmp=$(mktemp -d)
finished=0
cleanup() {
  rm -rf "$tmp"
  if [ "$finished" = 0 ]; then rm -rf "$name"; fi
}
trap cleanup EXIT

# The target hd loads the renderer for, as hd's own installer picks it:
# an x86_64 shell under Rosetta on Apple silicon still runs the arm64 hd.
case "$(uname -s)" in
  Darwin) os=apple-darwin ;;
  Linux) os=unknown-linux-gnu ;;
  MINGW* | MSYS* | CYGWIN*) os=pc-windows-msvc ;;
  *) os="" ;;
esac
case "$(uname -m)" in
  arm64 | aarch64) arch=aarch64 ;;
  x86_64 | amd64) arch=x86_64 ;;
  *) arch="" ;;
esac
if [ "$os" = apple-darwin ] && [ "$arch" = x86_64 ] &&
  [ "$(sysctl -n hw.optional.arm64 2>/dev/null || echo 0)" = 1 ]; then
  arch=aarch64
fi
triple="$arch-$os"
if [ -z "$os" ] || [ -z "$arch" ]; then
  command -v rustc >/dev/null 2>&1 || fail "cannot tell this machine's target; install Rust (https://rustup.rs) and run again"
  triple=$(rustc -vV | sed -n 's/^host: //p')
fi
case "$triple" in
  *-apple-*) library=libhd_motion.dylib ;;
  *-windows-*) library=hd_motion.dll ;;
  *) library=libhd_motion.so ;;
esac

# A checkout: the folder this script is in, when it is nippo's.
here=""
case "$0" in
  */install.sh) here=$(cd "$(dirname "$0")" && pwd) ;;
esac

say "fetching the starter"
git clone --quiet --depth 1 "https://github.com/$starter" "$tmp/starter" ||
  fail "cannot fetch $starter"
rm -rf "$tmp/starter/.git"
cp -R "$tmp/starter" "$name"

if [ -n "$here" ] && [ -d "$here/native/provider" ]; then
  nippo="$here"
else
  version="${NIPPO_VERSION:-}"
  if [ -z "$version" ]; then
    version=$(git ls-remote --tags --refs "https://github.com/$repo" 'v*' |
      sed 's#.*refs/tags/##' | sort -V | tail -n 1)
    [ -n "$version" ] || fail "$repo has no release yet"
  fi
  say "fetching nippo $version"
  git -c advice.detachedHead=false clone --quiet --depth 1 --branch "$version" \
    "https://github.com/$repo" "$tmp/nippo" || fail "cannot fetch $repo at $version"
  rm -rf "$tmp/nippo/.git"
  mv "$tmp/nippo" "$name/.nippo"
  nippo="$(cd "$name/.nippo" && pwd)"
fi

built="$nippo/native/$triple/$library"
force="${NIPPO_BUILD_NATIVE:-0}"

# The renderer, first from the release's downloads: the file for this
# target, checked against SHA256SUMS. A release without one, or a machine
# without curl or wget and a SHA-256 tool, falls through to building.
if [ ! -f "$built" ] && [ "$force" != 1 ] && [ "$nippo" != "$here" ]; then
  if command -v curl >/dev/null 2>&1; then
    fetch() { curl -fsSL "$1" -o "$2" 2>/dev/null; }
  elif command -v wget >/dev/null 2>&1; then
    fetch() { wget -q "$1" -O "$2"; }
  fi
  if command -v sha256sum >/dev/null 2>&1; then
    digest() { sha256sum "$1" | cut -d' ' -f1; }
  elif command -v shasum >/dev/null 2>&1; then
    digest() { shasum -a 256 "$1" | cut -d' ' -f1; }
  fi
  asset="$triple-$library"
  base="https://github.com/$repo/releases/download/$version"
  if command -v fetch >/dev/null 2>&1 && command -v digest >/dev/null 2>&1 &&
    fetch "$base/SHA256SUMS" "$tmp/SHA256SUMS" && fetch "$base/$asset" "$tmp/$asset"; then
    want=$(awk -v name="$asset" '$2 == name { print $1 }' "$tmp/SHA256SUMS")
    [ -n "$want" ] || fail "$asset is missing from the release's SHA256SUMS"
    [ "$(digest "$tmp/$asset")" = "$want" ] || fail "the downloaded $asset doesn't match its checksum; nothing was installed"
    mkdir -p "$nippo/native/$triple"
    mv "$tmp/$asset" "$built"
    say "downloaded nippo's renderer for $triple"
  fi
fi

# Otherwise the renderer is built here, which needs Rust.
if [ ! -f "$built" ] || [ "$force" = 1 ]; then
  command -v cargo >/dev/null 2>&1 || fail "nippo has no prebuilt renderer for $triple, so it must be built, which needs Rust; install it from https://rustup.rs and run again"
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
# The template depends on the newest release; point it at this copy.
hd remove nippo >/dev/null
if [ "$nippo" = "$here" ]; then
  hd add "$nippo" >/dev/null || fail "hd add $nippo failed in $name"
else
  hd add ./.nippo >/dev/null || fail "hd add ./.nippo failed in $name"
fi
git init --quiet 2>/dev/null || true
say "checking $name"
hd test >/dev/null || fail "the starter's tests fail in $name; run hd test there to see why"
finished=1

say "
created $name. Render the video:

  cd $name
  hd run --release -- render hello --out hello.mp4

and edit src/hello.hd to make it yours."
