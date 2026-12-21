# PE analysis and comparison rules

## Parsing

The header is validated with goblin. Section mapping and export/import table traversal use checked byte reads and explicit limits. RVA mapping requires bytes backed by the file. Overlapping mappings, out-of-range tables, excessive counts and unterminated strings are treated as malformed.

The parser supports PE32 and PE32+ and identifies x86, x64 and ARM64 machine values. Other machine values are displayed as unknown. It reads normal import descriptors and RVA-based or legacy VA-based delay descriptors. Bound imports without a recoverable name table can remain unresolved.

Export address table slots retain ordinal, RVA, all associated names and a forwarder target when the RVA points inside the export directory. Empty slots are skipped. Duplicate names assigned to different ordinals make the export table incomplete.

## Matching

Named access points are matched by case-sensitive name. Ordinal-only slots are matched by ordinal. If a slot changes between named and ordinal-only form, the ordinal is compared on both sides and named access changes are reported separately. Alias sets and forwarder targets are compared. Direct RVA changes are recorded in details but do not alone count as API changes.

Import keys consist of the lowercased library name, symbol name or ordinal, and normal/delay mode. Library-level entries allow dependency changes to be reported separately from symbol changes.

## Risks

Removed names or ordinal-only access points and architecture changes are high risk. Ordinal or forwarder changes and newly required imports are medium risk. Added exports and alias additions are low risk. These findings describe potential structural effects. Actual ABI compatibility requires source or type information and integration testing.

When a table is incomplete, the corresponding comparison is skipped to avoid reporting fabricated removals. Warnings appear in the UI and JSON report.
