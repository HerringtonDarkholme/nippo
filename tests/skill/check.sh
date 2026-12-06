#!/bin/sh
# Checks the nippo skill's examples (skills/nippo/examples/) the way a
# project uses them: compile, test, run nippo's checks, and draw a frame of
# each into build/ to look at. Needs ffmpeg, and a GPU for the frames.
set -eu
cd "$(dirname "$0")"
[ -f assets/clip.mp4 ] || ./make-assets.sh
hd check
hd test
mkdir -p build
for name in title scenes media; do
  hd run --release -- check "$name"
  hd run --release -- still "$name" --at 2000 --out "build/$name.png"
done
echo "examples check out; frames in tests/skill/build/"
