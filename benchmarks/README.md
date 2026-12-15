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

These measurements exclude app startup, GPUI rendering, keyboard input and worker scheduling. They do not measure Finder or compare frontends. For the video, show the query and the matching project while explaining the timing boundary. Measure launch to first populated frame and keypress to visible results separately before making UI speed claims.
