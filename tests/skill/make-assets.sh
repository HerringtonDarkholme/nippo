#!/bin/sh
# The files skills/nippo/examples/media.hd reads, made with ffmpeg, into
# assets/ (not committed).
set -eu
cd "$(dirname "$0")"
mkdir -p assets
ffmpeg -v error -y -f lavfi -i "testsrc2=size=640x360:rate=30" -frames:v 1 assets/logo.png
ffmpeg -v error -y -f lavfi -i "testsrc=size=480x270:rate=30:duration=4" \
  -f lavfi -i "sine=frequency=550:duration=4" -c:v libx264 -pix_fmt yuv420p -c:a aac -shortest assets/clip.mp4
ffmpeg -v error -y -f lavfi -i "sine=frequency=330:duration=4" -ac 2 -c:a libmp3lame -q:a 4 assets/music.mp3
ffmpeg -v error -y -f lavfi -i "sine=frequency=880:duration=0.3" -ac 1 assets/hit.wav
cat > assets/mark.svg <<'SVG'
<svg xmlns="http://www.w3.org/2000/svg" width="400" height="400" viewBox="0 0 400 400">
  <rect x="20" y="20" width="360" height="360" rx="48" fill="#38bdf8"/>
  <circle id="dot" cx="200" cy="200" r="110" fill="#a3e635"/>
</svg>
SVG
echo "made assets/"
