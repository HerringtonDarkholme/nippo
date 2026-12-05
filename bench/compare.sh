#!/usr/bin/env bash
# Renders the same piece with nippo (project `bench-showcase`) and with its
# Remotion copy (bench/remotion), alternating, and prints each run's time.
# Alternating spreads other load on the machine over both; run it on a
# quiet machine for numbers worth quoting.
#
#   bench/compare.sh          # two rounds
#   ROUNDS=3 bench/compare.sh
set -euo pipefail
cd "$(dirname "$0")/.."
ROUNDS="${ROUNDS:-2}"
mkdir -p build/bench
for round in $(seq 1 "$ROUNDS"); do
	echo "== round $round, $(uptime | sed 's/.*load/load/')"
	echo "-- nippo"
	/usr/bin/time -p hd run --release -- render bench-showcase --out build/bench/nippo.mp4 2>&1 | grep -E "fps|^real"
	echo "-- remotion"
	# The bundle is built once and reused after the first round.
	(cd bench/remotion && SKIP_BUNDLE=$([ "$round" = 1 ] && echo "" || echo 1) /usr/bin/time -p ./render.sh 2>&1 | grep -E "^(remotion|concurrency|bundle|render|real)")
done
