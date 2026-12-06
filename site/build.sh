#!/bin/sh
# Builds the GitHub Pages site into OUT: this folder's page, the docs and
# the agent skill as pages (pandoc 3.14, with links.lua and doc.html), the
# starter's font, the two videos, and stills cut from the film with ffmpeg. The videos
# live on the site-media release, not in git, so a dependency fetch of nippo
# stays small:
#
#   gh release download site-media -p construct.mp4 -p title.mp4 -D media
#   site/build.sh media/construct.mp4 media/title.mp4 _site
#
# To replace a video: gh release upload site-media FILE --clobber.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
film=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
clip=$(cd "$(dirname "$2")" && pwd)/$(basename "$2")
mkdir -p "$3"
out=$(cd "$3" && pwd)
cd "$here/.."

mkdir -p "$out/media" "$out/fonts"
cp "$here/index.html" "$here/style.css" "$here/site.js" "$out/"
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
# The markdown, as pages at the same paths: a.md is a.html, and a folder's
# README.md its index.html. doc.html's sidebar lists them.
NIPPO_PAGES="docs/getting-started.md docs/background.md $(echo docs/design/*.md) \
docs/design/showcase/particle-construct.md skills/nippo/SKILL.md skills/nippo/api.md"
export NIPPO_PAGES
for md in $NIPPO_PAGES; do
  html=$(echo "$md" | sed 's#README\.md$#index.html#; s#\.md$#.html#')
  depth=$(echo "$html" | tr -cd / | wc -c)
  root=$(printf '%*s' "$depth" '' | sed 's# #../#g')
  title=$(grep -m1 '^# ' "$md" | sed 's/^# //; s/`//g')
  mkdir -p "$out/$(dirname "$html")"
  pandoc "$md" -f gfm+yaml_metadata_block -t html5 \
    --template "$here/doc.html" --lua-filter "$here/links.lua" \
    --toc --toc-depth=3 --syntax-highlighting=none \
    -V root="$root" -V source="$md" -M pagetitle="$title" -o "$out/$html"
done
echo "built $out"
