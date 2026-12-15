#!/usr/bin/env python3
"""Idle memory of a macOS app binary, including WebKit helper processes it starts.

Usage: benchmarks/idle_memory.py BINARY [runs] [seconds]
Sums resident memory of the app and any com.apple.WebKit.* process that appeared after launch.
"""
import statistics, subprocess, sys, time

binary, runs, wait = sys.argv[1], int(sys.argv[2]) if len(sys.argv) > 2 else 5, float(sys.argv[3]) if len(sys.argv) > 3 else 10

def procs():
    out = subprocess.run(["ps", "-axo", "pid=,rss=,comm="], capture_output=True, text=True).stdout
    return {int(p): (int(r), c) for p, r, c in (l.split(None, 2) for l in out.splitlines())}

totals, helpers = [], []
for _ in range(runs):
    before = procs()
    app = subprocess.Popen([binary], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    time.sleep(wait)
    now = procs()
    web = [r for pid, (r, c) in now.items() if pid not in before and "com.apple.WebKit" in c]
    totals.append((now[app.pid][0] + sum(web)) / 1024)
    helpers.append(len(web))
    app.terminate(); app.wait(); time.sleep(2)
print(f"binary,{binary}\nidle_rss_mib_median,{statistics.median(totals):.1f}\nmin,{min(totals):.1f}\nmax,{max(totals):.1f}\nwebkit_helpers,{max(helpers)}")
