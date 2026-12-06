#!/bin/sh
# Builds the GitHub Pages site into OUT: this folder's page, the docs and
# the agent skill as pages (pandoc 3.14, with links.lua and doc.html), the
# site's font, the two videos, and stills cut from the film with ffmpeg. The videos
# live on the site-media release, not in git, so a dependency fetch of nippo
# stays small. The skill comes from a checkout of nippo-skill, by default
# beside this one (NIPPO_SKILL names another):
#
#   git clone https://github.com/HerringtonDarkholme/nippo-skill ../nippo-skill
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
skill=$(cd "${NIPPO_SKILL:-../nippo-skill}" && pwd)
# The skill's pages keep their paths, skills/nippo/..., through a link that
# goes when the build ends.
if [ ! -e skills ]; then
  ln -s "$skill/skills" skills
  trap 'rm -f skills' EXIT
fi

mkdir -p "$out/media" "$out/fonts"
cp "$here/index.html" "$here/style.css" "$here/site.js" "$out/"
cp "$here/fonts/Figtree.ttf" "$here/fonts/Figtree-LICENSE.txt" "$out/fonts/"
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
skills/nippo/SKILL.md skills/nippo/api.md"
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
# For language models (llmstxt.org), made here and never committed:
# llms.txt indexes the pages; llms-full.txt holds, as one file, what writing
# a nippo video needs.
site=https://herringtondarkholme.github.io/nippo
cat > "$out/llms.txt" <<EOF
# nippo

> nippo is a video library for hd (https://github.com/HerringtonDarkholme/hd-lang), made for AI coding agents. A video is an hd program: every frame is a pure function of time, drawn on the GPU by a native renderer (Vello on WebGPU) and encoded with ffmpeg.

Start a project with \`hd new -t HerringtonDarkholme/nippo-starter my-video\`, then \`hd fetch\`, which downloads nippo's prebuilt renderer for macOS or Linux. Render with \`hd run --release -- render hello --out hello.mp4\`. Everything a project names comes from \`dep.nippo\`. hd is not Python or Rust; the hd-lang skill (https://github.com/HerringtonDarkholme/hd-skill) teaches the language.

## Docs

- [Getting started]($site/docs/getting-started.html): create, render, check and fix a project; its own fonts, images, audio, footage and SVG
- [The nippo skill]($site/skills/nippo/SKILL.html): the model, the check-and-look loop, and mistakes the compiler doesn't catch
- [nippo by job]($site/skills/nippo/api.html): every public name, grouped by what it does
- [Everything above, as one file]($site/llms-full.txt): the docs, the skill and three complete example projects

## Examples

- [A title card](https://github.com/HerringtonDarkholme/nippo-skill/blob/main/skills/nippo/examples/title.hd): word reveals, a spring, a glow, fades
- [Scenes](https://github.com/HerringtonDarkholme/nippo-skill/blob/main/skills/nippo/examples/scenes.hd): transitions, stagger, keyframes, retiming and a WGSL shader
- [Media](https://github.com/HerringtonDarkholme/nippo-skill/blob/main/skills/nippo/examples/media.hd): a project's own image, footage, music, sound effect and SVG
- [The starter project](https://github.com/HerringtonDarkholme/nippo-starter): a five-second video with tests, and agent skills for hd and nippo

## Design

- [Overview]($site/docs/design/index.html): goals and principles
- [Authoring]($site/docs/design/1-authoring.html): projects, views, components and the builder style
- [Time]($site/docs/design/2-time.html): clocks, clips, series, retiming and easing
- [Content]($site/docs/design/3-content.html): text, morphs, captions, charts and prepared assets
- [Verification]($site/docs/design/6-verification.html): the checks a video declares

## Optional

- [Rendering]($site/docs/design/4-rendering.html): how frames are drawn
- [The native boundary]($site/docs/design/5-native.html): the renderer's C interface
- [Background]($site/docs/background.html): research and the reasons for decisions
- [Source](https://github.com/HerringtonDarkholme/nippo)
EOF
{
  printf '# nippo: everything needed to write a nippo video\n\n'
  printf 'nippo is a video library for hd, made for AI coding agents. Below, as one file:\n'
  printf 'getting started, the agent skill, the API by job, three complete example\n'
  printf 'projects (each checked against nippo), and the design chapters on authoring,\n'
  printf 'time, content and checks. Source: https://github.com/HerringtonDarkholme/nippo\n'
  for f in docs/getting-started.md skills/nippo/SKILL.md skills/nippo/api.md \
    skills/nippo/examples/title.hd skills/nippo/examples/scenes.hd skills/nippo/examples/media.hd \
    docs/design/README.md docs/design/1-authoring.md docs/design/2-time.md \
    docs/design/3-content.md docs/design/6-verification.md; do
    printf '\n\n================================================================\n'
    printf 'File: %s\n' "$f"
    printf '================================================================\n\n'
    case "$f" in
      *.hd) printf '```hd\n'; cat "$f"; printf '```\n' ;;
      *) cat "$f" ;;
    esac
  done
} > "$out/llms-full.txt"

echo "built $out"
