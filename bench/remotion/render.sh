#!/usr/bin/env bash
# Renders the Remotion replica of the nippo showcase to out/showcase.mp4
# (1920x1080, 30 fps, 1260 frames, H.264 + the score as AAC) and prints wall times.
#
#   ./render.sh                  # Remotion's default concurrency, --gl=angle
#   CONCURRENCY=14 ./render.sh   # any value `remotion render --concurrency` takes (e.g. 8, 50%)
#   GL=swangle ./render.sh       # another --gl mode
#   SKIP_BUNDLE=1 ./render.sh    # reuse out/bundle from a previous run
set -euo pipefail
cd "$(dirname "$0")"

GL="${GL:-angle}"
ARGS=(--codec=h264 --gl="$GL")
if [ -n "${CONCURRENCY:-}" ]; then
	ARGS+=(--concurrency="$CONCURRENCY")
	CONC_DESC="$CONCURRENCY"
else
	CONC_DESC="default ($(node -e 'console.log(Math.round(Math.min(8, Math.max(1, require("os").cpus().length / 2))))'))"
fi

# The footage and the score come from the nippo side: the score is the first
# 42 s of the showcase's sound.
[ -f public/footage.mp4 ] || cp ../../assets/footage.mp4 public/
[ -f public/showcase-score.wav ] || ffmpeg -v error -i ../../build/nippo-showcase.mp4 -t 42 -vn -ac 1 -ar 48000 public/showcase-score.wav

now() { node -e 'console.log(Date.now())'; }
mkdir -p out

t0=$(now)
if [ -z "${SKIP_BUNDLE:-}" ]; then
	npx remotion bundle src/index.ts --out-dir out/bundle >/dev/null
fi
t1=$(now)
npx remotion render out/bundle Showcase out/showcase.mp4 "${ARGS[@]}"
t2=$(now)

GL_MODE="$GL" CONC_DESC="$CONC_DESC" node -e '
const [t0, t1, t2] = process.argv.slice(1).map(Number);
const r = (t2 - t1) / 1000;
console.log("");
console.log(`remotion     ${require("remotion/package.json").version}`);
console.log(`gl           ${process.env.GL_MODE}`);
console.log(`concurrency  ${process.env.CONC_DESC}`);
console.log(`bundle       ${((t1 - t0) / 1000).toFixed(1)} s`);
console.log(`render       ${r.toFixed(1)} s  (${(1260 / r).toFixed(1)} frames/s)`);
console.log(`wall total   ${((t2 - t0) / 1000).toFixed(1)} s`);
' "$t0" "$t1" "$t2"
