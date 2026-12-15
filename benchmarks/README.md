# Pfadfinder backend timings

Run `./benchmarks/run.sh > /tmp/pfadfinder.csv` from the project root. Close builds first. The harness scans the same developer roots as Projects and runs local Git status. It writes the benchmark catalog to a temporary directory. The CSV contains aggregate counts and timings only.

## December 15, 2026

Apple M4, macOS 27.2.1, Rust 1.100.1, release profile, desktop feature disabled. The [recorded run](m4.csv) used 39,282 local file and directory paths and 172 projects. One warm-up iteration per operation is excluded. Each row below is the median of the listed samples.

| Operation | Samples | Median |
| --- | ---: | ---: |
| Laravel Rust read and rank 172 cached projects | 21 | 0.30 ms |
| Fuzzy palette query `lrvltpc` | 21 | 8.37 ms |
| Palette filter `ext:rs` | 21 | 2.59 ms |
| Laravel Rust upsert 172 projects and reload list | 21 | 2.14 ms |
| Discover projects and paths on disk | 5 | 124.98 ms |
| Detect stacks and collect Git status for all projects | 5 | 978.03 ms |

The SQLite database is populated before measurement with real project metadata and 100 synthetic visits. The read includes sorting by recency. Sync reuses the same project snapshots. Search calls the shared ranking function over the in-memory catalog, including sorting and returning up to 35 hits. The UI displays a subset. The last two measurements run independently with warm filesystem caches. Machine load, repository state and file layout affect these results.

These backend measurements exclude app startup, GPUI rendering, keyboard input and worker scheduling. The desktop measurements below cover those.

## Desktop app

Build with `cd native && cargo build --release --features desktop-bench --target-dir ../target`, then run `benchmarks/desktop.py target/release/pfadfinder-native 10`. The `desktop-bench` feature is off in normal builds. It points the catalog at a temporary database, waits for the scan, opens ⌘K, types `lrvltp` and then measures the final `c` three times. Each latency sample runs from dispatching the keystroke to GPUI's next-frame callback after the results arrive from the background worker. It excludes hardware input and display scan-out. The first launch fills the catalog and is excluded. [Recorded run](m4-desktop.csv), 175 projects:

| Measurement | Samples | Median | Range |
| --- | ---: | ---: | ---: |
| Launch to first frame with cached projects | 10 | 229 ms | 209–261 ms |
| Launch to frame after full rescan and Git status | 10 | 1.33 s | 1.25–1.50 s |
| Keystroke to frame with palette results | 30 | 28 ms | 19–35 ms |
| Peak resident memory per run | 10 | 114 MiB | 113–115 MiB |

## GPUI vs the WebView prototype

Pfadfinder started as a Tauri app with an HTML frontend. It is not in this repository, and its features differ slightly. `benchmarks/idle_memory.py BINARY 5 10` launches a release binary, waits 10 seconds and adds the resident memory of the app and the WebKit processes it started. [Recorded run](m4-memory.csv):

| Build | Idle memory (median of 5) | WebKit processes | Stripped binary |
| --- | ---: | ---: | ---: |
| Tauri + WebView | 176 MiB | 3 | 21 MiB |
| GPUI | 108 MiB | 0 | 41 MiB |

Resident memory counts shared system pages, so treat it as an approximation. The GPUI binary is larger because it ships its renderer, while Tauri uses the system WebKit.
