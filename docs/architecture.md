# Architecture

DllDiff separates file inspection, comparison and presentation.

- `src/core/` reads PE headers and bounded tables, hashes bytes, compares normalized access points, classifies risks and writes JSON. The library can be used without starting the desktop UI.
- `src/workers/` runs file analysis, comparisons, report loading and report export on background threads. Generation IDs discard stale file and comparison results. Cancellation is cooperative during file reads and comparison loops.
- `src/ui/` contains the palette, reusable visual components and workspace views. The UI consumes owned core models and never parses PE bytes.
- `src/app.rs` coordinates navigation, selection, worker events and the current report. Large tables use virtual rows and cached filters.
- `src/storage.rs` maintains the local theme and a bounded index of saved reports.

Selected files are read once into a bounded buffer. Parsing and hashing use that same buffer, so metadata and hash describe the analyzed bytes. The parser does not call operating-system DLL loading APIs. A change to the file after selection requires selecting it again.

The report model is serializable and carries a schema version. JSON export and local history use the same report structure. History files are stored in the user's local application data directory.
