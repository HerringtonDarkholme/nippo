#!/bin/sh
# Builds the GitHub Pages site into OUT: this folder's page, the starter's
# font, the two videos, and stills cut from the film with ffmpeg. The videos
# live on the site-media release, not in git, so a dependency fetch of nippo
# stays small:
#
#   gh release download site-media -p construct.mp4 -p title.mp4 -D media
#   site/build.sh media/construct.mp4 media/title.mp4 _site
#
# To replace a video: gh release upload site-media FILE --clobber.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
film=$1
clip=$2
out=$3

mkdir -p "$out/media" "$out/fonts"
cp "$here/index.html" "$here/style.css" "$out/"
cp "$here/../templates/starter/fonts/Figtree.ttf" "$here/../templates/starter/fonts/Figtree-LICENSE.txt" "$out/fonts/"
cp "$film" "$out/media/construct.mp4"
cp "$clip" "$out/media/title.mp4"

# still SOURCE SECONDS NAME WIDTH
still() {
  ffmpeg -v error -y -ss "$2" -i "$1" -frames:v 1 -vf "scale=$4:-2" -q:v 4 "$out/media/$3.jpg"
}
still "$film" 6 poster 1920
still "$clip" 3 title 1280
# The film's scenes, by the second the tour shows; index.html names them.
for t in 18 31 45 52 60 70 76 94; do
  still "$film" "$t" "scene-$t" 1280
done
echo "built $out"
