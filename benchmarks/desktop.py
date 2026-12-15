#!/usr/bin/env python3
"""Launch the desktop-bench build repeatedly and print launch, latency and memory figures.

Build first:
  cd native && cargo build --release --features desktop-bench --target-dir ../target
Usage: benchmarks/desktop.py [path/to/pfadfinder-native] [runs]
The catalog lives in a temporary directory; the first launch fills it and is excluded.
"""
import os, re, statistics, subprocess, sys, tempfile, time

binary = sys.argv[1] if len(sys.argv) > 1 else os.path.join(os.path.dirname(__file__), "../target/release/pfadfinder-native")
runs = int(sys.argv[2]) if len(sys.argv) > 2 else 6
db = tempfile.mkdtemp(prefix="pfadfinder-bench-")

def launch():
    env = dict(os.environ, PFADFINDER_BENCH_DB=db)
    start = time.time_ns()
    p = subprocess.run(["/usr/bin/time", "-l", binary], env=env, capture_output=True, text=True, timeout=120)
    marks, results = {}, []
    for line in p.stdout.splitlines():
        parts = line.split(",")
        if parts[0] in ("populated", "ready"):
            marks[parts[0]] = (int(parts[1]) - start) / 1e6
            marks[parts[0] + "_count"] = int(parts[2])
        elif parts[0] == "result":
            results.append(int(parts[1]) / 1e6)
    rss = int(re.search(r"(\d+)\s+maximum resident set size", p.stderr).group(1)) / 2**20
    assert len(results) == 3, (p.returncode, p.stdout[-500:], p.stderr[-800:])
    return marks, results, rss

launch()  # fills the catalog
rows = [launch() for _ in range(runs)]
med = lambda xs: statistics.median(xs)
pop = [m["populated"] for m, _, _ in rows]
ready = [m["ready"] for m, _, _ in rows]
lat = [x for _, r, _ in rows for x in r]
rss = [r for _, _, r in rows]
print("metric,samples,median,min,max")
for name, xs in [("launch_to_cached_projects_frame_ms", pop), ("launch_to_scan_complete_frame_ms", ready),
                 ("keypress_to_results_frame_ms", lat), ("peak_rss_mib", rss)]:
    print(f"{name},{len(xs)},{med(xs):.2f},{min(xs):.2f},{max(xs):.2f}")
print(f"projects,{rows[0][0]['ready_count']},,,")
