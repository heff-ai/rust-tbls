# rust-tbls

`rust-tbls` (`rtbls`) is a standalone, pure-Rust implementation of `tbls`, the CI-friendly database schema documentation tool. It inspects live databases or schema snapshots, generates Markdown documentation and ER diagrams (SVG, PNG, JPG, DOT, Mermaid, PlantUML), lints schema conventions, checks documentation coverage, and diffs schemas - all from a single native binary with no Go runtime, no CGo, and no external Graphviz binary required.

`rust-tbls` originated from [k1LoW/tbls](https://github.com/k1LoW/tbls) (compatibility baseline commit `96cf3c7b`, December 2026) and is maintained independently as a Rust-native project.

## Why a Rust Implementation

- **Fast startup and low memory:** Starts 15x to 20x faster than the Go release binary (3.92 ms warm and 16.6 ms cold for `rtbls version`, vs 74.7 ms and 243.9 ms for Go) and uses 4x to 9x less peak RSS on small and medium schemas.
- **Smaller single binary:** 37.6 MB stripped release binary (29.1 MB with fat LTO), compared to 100.6 MB for the Go release binary.
- **Pure-Rust ER rendering and SQLite inspection:** Renders DOT, SVG, PNG, and JPG ER diagrams natively via `graphviz-pure` and `resvg` (no WebAssembly Graphviz runtime) and inspects SQLite databases through a native Rust catalog reader (`sqlite-catalog`) with no C `libsqlite3` dependency.
- **No incidental telemetry:** Cloud drivers (Snowflake, Databricks, Spanner) omit background usage telemetry.

## Installation

### From Source

Requires Rust (edition 2024, `rustc` 1.85+):

```sh
git clone https://github.com/heff-ai/rust-tbls.git
cd rust-tbls
cargo build --release -p rtbls
./target/release/rtbls version
```

Prebuilt release binaries for Linux, macOS, and Windows are produced by the release workflow. See the [Installation](https://github.com/heff-ai/rust-tbls/wiki/Installation) wiki page for full instructions.

## Quick Usage

Generate Markdown documentation and ER diagrams for a database:

```sh
rtbls doc postgres://user:pass@localhost:5432/mydb ./docs/schema
```

Export a schema snapshot to JSON, YAML, Mermaid, PlantUML, DOT, or XLSX:

```sh
rtbls out -t json sqlite:///path/to/app.db > schema.json
rtbls out -t mermaid json://schema.json
rtbls out -t xlsx json://schema.json > schema.xlsx
```

Inspect tables, lint against `.rtbls.yml` rules, diff two schemas, or measure documentation coverage:

```sh
rtbls ls postgres://user:pass@localhost:5432/mydb
rtbls lint postgres://user:pass@localhost:5432/mydb
rtbls diff postgres://user:pass@localhost:5432/mydb ./docs/schema
rtbls coverage postgres://user:pass@localhost:5432/mydb
```

See the [Usage](https://github.com/heff-ai/rust-tbls/wiki/Usage), [Supported databases](https://github.com/heff-ai/rust-tbls/wiki/Supported-databases), and [Output formats](https://github.com/heff-ai/rust-tbls/wiki/Output-formats) wiki pages for configuration and driver details.

## Benchmark Summary

Baseline measurements recorded on 2026-12-13 (4 vCPU Intel Xeon @ 2.10 GHz, 15 GB RAM, Ubuntu 24.04) comparing upstream `k1LoW/tbls` (`96cf3c7b`, Go 1.27.3) against the `rust-tbls` (`rtbls`) release build (`rustc` 1.97.0):

| Workload | Go | Rust | Rust is… | Peak memory<br>Go → Rust | |
| :--- | ---: | ---: | :---: | :---: | :---: |
| Startup and everyday commands | | | | | |
| Warm startup<br> | `rtbls version` | 74.7 ms | **3.92 ms** | ### 19× faster | 64 → 7 MB<br>**9× less** |
| Cold startup<br>`rtbls version` | 243.9 ms | **16.6 ms** | ### 15× faster | 64 → 7 MB<br>**9× less** | |
| `doc` without ER<br>small schema, `json://` | 89.0 ms | **7.37 ms** | ### 12× faster | 67 → 10 MB<br>**6.7× less** | |
| `doc` with SVG ER<br>medium schema, `json://` | 2.29 s | **1.30 s** | **1.8× faster** | 108 → 26 MB<br>**4.2× less** | |
| Large schema (5,096 tables) | | | | | |
| `out -t xlsx` | *did not finish*<br>killed after 45 min | **7.62 s** | ### 🚀 &gt;350× faster | &gt;1.5 GB → 861 MB<br>**&gt;1.7× less** | |
| `out -t config` | \~11 min | **15.9 s** | ### 🚀 42× faster | not measured → 216 MB | |
| Whole-schema SVG ER | 12.4 min | **1.6 min** | **7.6× faster** | 684 → 559 MB<br>1.2× less | |
| `doc` with SVG ER<br>`json://` | 15 min | **2.7 min** | **5.6× faster** | 2,050 → 559 MB<br>**3.7× less** | |
| Distribution | | | | | |
| Stripped binary size | 100.6 MB | **37.6 MB**<br>29.1 MB with fat LTO | **2.7× smaller**<br>3.5× with fat LTO | — | |


Speedup = Go median ÷ Rust median wall time. Large headings mark wins of 10× or more; 🚀 marks workloads where Go was impractical.

Where Go is faster: on the 5,096-table schema read from a 31.6 MB `json://` file, commands dominated by JSON deserialization (`ls`, `lint`, `coverage`, `out -t json/md/dot/mermaid`, and single-table ER) are 1.0x to 1.45x slower in Rust; against live PostgreSQL on the same schema, Rust ranges from 1.25x faster to 4% slower.

Full methodology, hardware details, raw `hyperfine` data, and all 10 charts are in [benchmarks/README.md](benchmarks/README.md) and the [Benchmarks](https://github.com/heff-ai/rust-tbls/wiki/Benchmarks) wiki page.

## Documentation

- [Wiki Home](https://github.com/heff-ai/rust-tbls/wiki)
- [Architecture of the port](https://github.com/heff-ai/rust-tbls/wiki/Architecture-of-the-port)
- [Compatibility with Go tbls](https://github.com/heff-ai/rust-tbls/wiki/Compatibility-with-Go-tbls)
- [Building from source](https://github.com/heff-ai/rust-tbls/wiki/Building-from-source)
- [Releasing](https://github.com/heff-ai/rust-tbls/wiki/Releasing)

## License

Licensed under the Apache License, Version 2.0. See [LICENSE](LICENSE) and [NOTICE](NOTICE) for upstream `k1LoW/tbls` (MIT) and vendored crate attributions.
