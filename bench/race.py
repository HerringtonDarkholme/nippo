#!/usr/bin/env python3
"""Times nippo and Remotion rendering the same film, with progress logs, for
the construct film's race scene (Scene 08).

Renders `bench-showcase` with nippo and its copy in bench/remotion with
Remotion, alternating, ROUNDS times each (odd, default 3), with the same
x264 settings: ultrafast at CRF 18 (PRESET=veryfast to change it), so the
renderers rather than x264 set the pace. Each run is timed from its process starting to its encoded
file being complete. The median run of each renderer supplies both its time
and its progress log. Writes bench/construct-race.json.

    python3 bench/race.py                 # 3 rounds
    ROUNDS=5 python3 bench/race.py
    OUT=/tmp/x.json python3 bench/race.py   # write elsewhere

Run on a quiet machine: other load on the CPU or GPU skews both sides.
The Remotion bundle must exist (bench/remotion/render.sh builds it).
"""
import json, os, platform, statistics, subprocess, sys, time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ROUNDS = int(os.environ.get("ROUNDS", "3"))
PRESET, CRF = os.environ.get("PRESET", "ultrafast"), "18"
FRAMES = 1260


def nippo_run():
    out = os.path.join(ROOT, "build/bench/race-nippo.mp4")
    os.makedirs(os.path.dirname(out), exist_ok=True)
    started = time.monotonic()
    log = [{"elapsed_ms": 0, "completed_frames": 0, "phase": "Preparing"}]
    proc = subprocess.Popen(
        ["hd", "run", "--release", "--", "render", "bench-showcase", "--progress",
         "--crf", CRF, "--preset", PRESET, "--out", out],
        cwd=ROOT, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True)
    for line in proc.stderr:
        ms = round((time.monotonic() - started) * 1000)
        line = line.strip()
        if line.startswith("frames "):
            log.append({"elapsed_ms": ms, "completed_frames": int(line.split()[1]), "phase": "Rendering"})
        elif line == "encoding":
            log.append({"elapsed_ms": ms, "completed_frames": FRAMES, "phase": "Encoding"})
    if proc.wait() != 0:
        sys.exit("nippo render failed")
    total = round((time.monotonic() - started) * 1000)
    log.append({"elapsed_ms": total, "completed_frames": FRAMES, "phase": "Complete"})
    return total, log


def remotion_run():
    remotion = os.path.join(ROOT, "bench/remotion")
    started = time.monotonic()
    proc = subprocess.run(["node", "race.mjs", "out/race.mp4", "", PRESET, CRF],
                          cwd=remotion, capture_output=True, text=True)
    if proc.returncode != 0:
        sys.exit("remotion render failed:\n" + proc.stderr[-2000:])
    total = round((time.monotonic() - started) * 1000)
    log = [json.loads(l) for l in proc.stdout.splitlines() if l.startswith("{")]
    # The script's clock starts after node does; the outer clock is the
    # one both renderers share, so shift the log to it.
    shift = total - log[-1]["elapsed_ms"]
    for entry in log[1:]:
        entry["elapsed_ms"] += shift
    log[-1]["elapsed_ms"] = total
    return total, log


def sysctl(name):
    return subprocess.run(["sysctl", "-n", name], capture_output=True, text=True).stdout.strip()


def main():
    # Warm builds: hd compiles the package on its first run after a change,
    # which is not rendering time.
    subprocess.run(["hd", "run", "--release", "--", "list"], cwd=ROOT, stdout=subprocess.DEVNULL, check=True)
    runs = {"nippo": [], "remotion": []}
    for k in range(ROUNDS):
        load = os.getloadavg()[0]
        for name, run in (("nippo", nippo_run), ("remotion", remotion_run)):
            total, log = run()
            runs[name].append((total, log))
            print(f"round {k + 1}  {name:9} {total / 1000:6.2f} s  (load {load:.1f})", flush=True)
    result = {"frames": FRAMES, "width": 1920, "height": 1080, "fps": 30}
    for name, done in runs.items():
        median = statistics.median_low([t for t, _ in done])
        total, log = next(r for r in done if r[0] == median)
        result[name] = {"total_ms": total, "runs_ms": [t for t, _ in done], "log": log}
    remotion_version = json.load(open(os.path.join(ROOT, "bench/remotion/node_modules/remotion/package.json")))["version"]
    cpus = os.cpu_count()
    result["conditions"] = {
        "codec": f"H.264 (x264 {PRESET}, CRF {CRF}) + AAC",
        "machine": sysctl("machdep.cpu.brand_string") or platform.machine(),
        "threads": cpus,
        "cache": "warm builds: nippo compiled, Remotion bundled beforehand",
        "runs": ROUNDS,
        "remotion": f"Remotion {remotion_version}, default concurrency",
    }
    path = os.environ.get("OUT") or os.path.join(ROOT, "bench/construct-race.json")
    with open(path, "w") as f:
        json.dump(result, f, indent=1)
    n, r = result["nippo"]["total_ms"], result["remotion"]["total_ms"]
    print(f"median  nippo {n / 1000:.2f} s  remotion {r / 1000:.2f} s  ratio {r / n:.2f}×  -> {path}")


if __name__ == "__main__":
    main()
