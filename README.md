# DllDiff

**A Windows desktop tool for comparing DLLs without executing them.**

DllDiff inspects Portable Executable (PE) files and highlights changes to exported access points and imported dependencies. It helps developers review the structural risks of a library update before running integration tests.

![DllDiff dashboard](assets/screenshots/dashboard.png)

## Features

- Select or drag two DLLs into the comparison workspace.
- Inspect architecture, PE headers, sections, file size and SHA-256.
- Compare named exports, ordinal-only exports, aliases and forwarded targets.
- Review normal and delay-loaded imports, including ordinal imports.
- Search and filter export results by status and risk, sort results and inspect details.
- Export a versioned JSON report and reopen recent local analyses.
- Switch between dark and light themes. No administrator rights are required.

![DllDiff comparison results](assets/screenshots/comparison.png)

## Run the release

Download `DllDiff-v1.0.0-win-x64.zip` from [Releases](https://github.com/EnesKeremAYDIN/DllDiff/releases/latest), extract it and start `DllDiff.exe`. The release includes a SHA-256 checksum for the executable. Windows 10 and 11 x64 are the target platforms. A working OpenGL 2.0+ graphics driver is required.

## Use

1. Open **Compare DLL** and choose an old and a new DLL, or drop files onto their cards.
2. Review the file metadata and any parser warnings, then select **Run comparison**.
3. Use the **Exports** and **Imports** tabs to inspect changes. Search, filter or sort export rows and select a row for details.
4. Select **Save JSON** to choose a report destination. Completed analyses also appear in **History**.

The repository includes two small, synthetic, non-executable PE fixtures in `examples/fixtures/`. Compare `old.dll` with `new.dll` to explore additions, removals, alias changes and a changed forwarder.

## Build from source

Install Rust with Cargo and the Visual Studio 2022 C++ Build Tools, including the Windows SDK. Rust 1.90 or newer is required. The repository locks dependency versions in `Cargo.lock`.

```powershell
cargo run --locked
```

On this machine, the project-local toolchain can also be used through `.\scripts\cargo.ps1 run --locked`. The wrapper falls back to Cargo on PATH when no local toolchain exists.

For a Windows x64 release package

```powershell
.\scripts\build-release.ps1
```

The script creates `release/DllDiff.exe`, a ZIP, documentation and a SHA-256 checksum. The x64 MSVC build uses the static C runtime. Graphics and Windows system libraries remain operating-system dependencies.

## Tests and quality checks

```powershell
cargo fmt --all -- --check
cargo test --locked --all-features
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo build --locked --release
```

Or run `.\scripts\check.ps1`. Tests include synthetic x86, x64 and ARM64 images, malformed headers and tables, cancellation, size limits, export and import changes, JSON round trips, and a Windows system DLL smoke test. The synthetic fixture generator can be run with `cargo run --example generate_fixtures -- <output-directory>`.

A command-line example uses the same core engine

```powershell
cargo run --example compare -- examples/fixtures/old.dll examples/fixtures/new.dll target/report.json
```

## JSON reports

Reports include `schema_version`, tool version, UTC Unix timestamp, both files' metadata and hashes, summary counts, export changes, import changes, risk findings and parser warnings. The Rust data model in `src/core/models.rs` defines the current schema. Export and import comparisons are skipped for a table that could not be parsed completely, and the report records a warning.

## Technical limitations

DllDiff performs static structural inspection. It never loads or executes the selected DLL. Export tables cannot establish function signatures, parameter types, calling conventions or actual ABI compatibility. A low-risk finding does not guarantee compatibility. RVA movement alone is not treated as an API change. Import changes may affect deployment and do not prove an ABI break.

Files are limited to 256 MiB, with bounded table and string sizes. Malformed or ambiguous tables produce warnings and suppress the corresponding comparison. Unresolved bound imports may prevent import comparison. The tool does not resolve dependency trees or validate signatures.

History and theme preferences are stored locally under `%LOCALAPPDATA%\DllDiff`. The most recent 20 reports are retained. Reports contain file paths and hashes, so review them before sharing.

## Technology

Rust, goblin, egui, eframe, egui_extras, rfd, serde, serde_json, thiserror, sha2 and tracing. See [architecture](docs/architecture.md) and [PE analysis rules](docs/pe-analysis.md).

## License

[MIT](LICENSE)
