# DllDiff final report

## Delivery

DllDiff 1.0.0 is a Windows x64 desktop application for static DLL comparison. The source, lockfile, tests, documentation and local release package are in this project directory. Nothing was published externally.

- Executable: `release/DllDiff.exe`
- Package: `release/DllDiff-v1.0.0-win-x64.zip`
- Integrity: `release/SHA256SUMS.txt`

Extract the ZIP and open `DllDiff.exe`. Select two DLLs under **Compare DLL**, run the comparison, inspect the export and import tables, and choose **Save JSON** to export a report.

## Implemented

- Static PE32/PE32+ header and section inspection, architecture detection and SHA-256.
- Named, ordinal-only, aliased and forwarded exports, with structural comparison.
- Normal and delay imports, including ordinal imports and dependency changes.
- High, medium and low structural risk findings with explanations.
- Native file selection and drag-and-drop, background analysis, read progress and cancellation.
- Searchable, filterable and sortable export results, import details and JSON export.
- Dashboard, local history, settings, about screen, dark and light palettes.
- Embedded application icon, release scripts, synthetic fixtures and Windows CI configuration.

## Architecture

The reusable Rust core in `src/core` owns parsing, normalization, comparison, risk assessment and report serialization. Goblin validates the PE header; bounded byte readers handle table traversal and aliases. The egui frontend consumes owned models. Workers perform file analysis, comparisons and report I/O outside the UI thread. Generation IDs discard stale results.

## Verification

Executed on Windows 10 Pro 22H2, x64, using Rust 1.100.1 and MSVC.

| Check | Result |
|---|---|
| `cargo fmt --all -- --check` | Passed |
| `cargo clippy --locked --all-targets --all-features -- -D warnings` | Passed |
| `cargo test --locked --all-features` | 22 passed, 0 failed |
| `cargo build --locked --release --target x86_64-pc-windows-msvc` | Passed |
| `scripts/smoke-release.ps1` | Passed, responsive DllDiff window |
| Synthetic fixture comparison and JSON deserialization | Passed |
| Embedded icon and x64 PE resource inspection | Passed |
| Release ZIP contents and executable SHA-256 | Verified |

Tests cover x86, x64 and ARM64 fixtures, malformed and truncated files, invalid RVAs, missing directories, size limits, cancellation, aliases, forwarders, ordinals, imports, JSON round trips and background JSON export. A Windows system DLL was inspected as data. A deterministic mutation test exercised 800 malformed inputs. Headless UI tests checked all workspace views in both themes at 760x520 and 1180x780 logical pixels.

The running UI was inspected and actual screenshots were captured from the application. The screenshot feature exercised the same file-loading and comparison paths using the included fixtures. Release startup was verified separately. Interactive native file dialogs and drag-and-drop were not fully exercised manually after Computer Use was stopped. The background export path and JSON contents were tested automatically.

## Fixes and safeguards

- Preserved export aliases and ordinal-only slots during matching.
- Suppressed comparisons for incomplete tables to avoid false removals.
- Added checked offsets, bounded strings and table sizes, and a 256 MiB file limit.
- Moved analysis and report I/O away from the UI thread.
- Embedded the icon and used a static C runtime for the x64 release.

## Limitations

- Windows 11 was not available for direct verification.
- Static export inspection cannot establish signatures, calling conventions or ABI compatibility.
- Unresolved bound imports and malformed tables can prevent a comparison. Warnings identify skipped analysis.
- OpenGL 2.0+ is required for the desktop renderer.
- Cancellation is cooperative. A bounded parsing operation can finish before cancellation takes effect.
- No code signing or installer is included. The portable ZIP is the distribution format.

## Rebuild

Run `.\scripts\build-release.ps1` from the project root. Use `.\scripts\check.ps1` for formatting, tests, lint and build checks. The Cargo wrapper uses the project-local Rust toolchain when available.
