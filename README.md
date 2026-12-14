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

<style>
  tiny-uppercase {
    text-transform: uppercase;
    font-size: 0.8em;
  }
  td, h2, h3, h4, h5 {
    display: table-cell;
    vertical-align: middle;
  }
  tiny {
    display: block;
    font-size: 0.6em;
    font-weight: lighter;
    font-style: italic;
    color: #ab4848;
    justify-self: start;
  }
  womp {
    color: #ab4848;
  }
  yay {
    color: #48ab48;
  }
</style>

<table>
  <thead>
    <tr>
      <th>Workload</th>
      <th>Go</th>
      <th>Rust</th>
      <th>Rust is…</th>
      <th>Peak memory<br>Go → Rust</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td colspan="5"><tiny-uppercase>Warm startup</tiny-uppercase></td>
    </tr>
    <tr>
      <td><code>rtbls version</code></td>
      <td>74.7 ms</td>
      <td>3.92 ms</td>
      <td><h4><yay>19× faster</yay></h4></td>
      <td>64 → 7 MB<br><b>9× less</b></td>
    </tr>
    <tr>
      <td>Cold startup</td>
      <td>243.9 ms</td>
      <td>16.6 ms</td>
      <td><h4><yay>15× faster</yay></h4></td>
      <td>64 → 7 MB<br><b>9× less</b></td>
    </tr>
    <tr>
      <td><code>doc</code> without ER</td>
      <td>89.0 ms</td>
      <td>7.37 ms</td>
      <td><h4><yay>12× faster</yay></h4></td>
      <td>67 → 10 MB<br><b>6.7× less</b></td>
    </tr>
    <tr>
      <td><code>doc</code> with SVG ER</td>
      <td>2.29 s</td>
      <td>1.30 s</td>
      <td><h5><yay>1.8× faster</yay></h5></td>
      <td>108 → 26 MB<br><b>4.2× less</b></td>
    </tr>
    <tr>
      <td colspan="5"><tiny-uppercase>Large schema (5,096 tables)</tiny-uppercase></td>
    </tr>
    <tr>
      <td><code>out -t xlsx</code></td>
      <td><womp>did not finish</womp><br><tiny>killed after 45 min</tiny></td>
      <td><b>7.62 s</b></td>
      <td><h3><yay>🚀 &gt;350× faster</yay></h3></td>
      <td>&gt;1.5 GB → 861 MB<br><b>&gt;1.7× less</b></td>
    </tr>
    <tr>
      <td><code>out -t csv</code></td>
      <td><womp>did not finish</womp><br><tiny>killed after 45 min</tiny></td>
      <td><b>7.62 s</b></td>
      <td><h3><yay>🚀 &gt;350× faster</yay></h3></td>
      <td>&gt;1.5 GB → 861 MB<br><b>&gt;1.7× less</b></td>
    </tr>
    <tr>
      <td>Whole-schema SVG ER</td>
      <td>12.4 min</td>
      <td><b>1.6 min</b></td>
      <td><h4><yay>7.6× faster</yay></h4></td>
      <td>684 → 559 MB<br>1.2× less</td>
    </tr>
    <tr>
      <td><code>doc</code> with SVG ER<br><code>json://</code></td>
      <td>15 min</td>
      <td><b>2.7 min</b></td>
      <td><h4><yay>5.6× faster</yay></h4></td>
      <td>2,050 → 559 MB<br><b>3.7× less</b></td>
    </tr>
    <tr>
      <td colspan="5"><tiny-uppercase>Distribution</tiny-uppercase></td>
    </tr>
    <tr>
      <td>Stripped binary size</td>
      <td>100.6 MB</td>
      <td><b>37.6 MB</b></td>
      <td><h4><yay>2.7× smaller</yay></h4></td>
      <td>29.1 MB with fat LTO <br><b>3.5× with fat LTO</b></td>
    </tr>
  </tbody>
</table>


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
