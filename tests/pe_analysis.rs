mod support;
use dlldiff::core::{
    errors::AnalysisError,
    models::*,
    pe_parser::{MAX_FILE_BYTES, analyze, parse_bytes},
};
use std::{path::Path, sync::atomic::AtomicBool};
use support::*;

fn parse(b: &[u8]) -> Image {
    parse_bytes(b, Path::new("fixture.dll")).unwrap()
}
#[test]
fn architectures_and_headers() {
    for (m, a, fmt) in [
        (0x14c, Architecture::X86, "PE32"),
        (0x8664, Architecture::X64, "PE32+"),
        (0xaa64, Architecture::Arm64, "PE32+"),
        (0x1234, Architecture::Other(0x1234), "PE32+"),
    ] {
        let i = parse(&fixture(m));
        assert_eq!(i.info.architecture, a);
        assert_eq!(i.info.pe_format, fmt);
        assert!(i.info.is_dll);
        assert_eq!(i.info.sections.len(), 1);
        assert_eq!(i.info.sha256.len(), 64);
    }
}
#[test]
fn exports_aliases_forwarder_and_ordinal() {
    let i = parse(&fixture(0x8664));
    assert!(i.exports_complete, "{:?}", i.warnings);
    assert_eq!(i.exports.len(), 3);
    assert!(i.exports[0].names.contains("Alpha"));
    assert!(i.exports[0].names.contains("Alias"));
    assert_eq!(i.exports[1].forwarder.as_deref(), Some("OTHER.Func"));
    assert_eq!(i.exports[2].ordinal, 7);
    assert!(i.exports[2].names.is_empty());
}
#[test]
fn imports_normal_delay_and_ordinal() {
    for machine in [0x14c, 0x8664, 0xaa64] {
        let i = parse(&fixture(machine));
        assert!(i.imports_complete, "{:?}", i.warnings);
        assert!(i.imports.iter().any(|x| x.library == "kernel32.dll"
            && x.symbol == ImportSymbol::Name("CreateFileW".into())
            && !x.delay));
        assert!(
            i.imports
                .iter()
                .any(|x| x.symbol == ImportSymbol::Ordinal(17))
        );
        assert!(i.imports.iter().any(|x| x.library == "user32.dll"
            && x.delay
            && x.symbol == ImportSymbol::Name("MessageBoxW".into())));
    }
}
#[test]
fn invalid_truncated_and_non_dll() {
    assert!(parse_bytes(b"not a PE", Path::new("x.dll")).is_err());
    let b = fixture(0x8664);
    for len in [0, 2, 63, 0x82, 0x98, 0x180, 0x201, 0x1100] {
        assert!(
            parse_bytes(&b[..len], Path::new("x.dll")).is_err(),
            "length {len}"
        );
    }
    let mut b = fixture(0x8664);
    put16(&mut b, 0x96, 2);
    assert!(matches!(
        parse_bytes(&b, Path::new("x.exe")),
        Err(AnalysisError::NotDll)
    ));
}
#[test]
fn absent_directories_are_empty() {
    let mut b = fixture(0x8664);
    let dirs = 0x98 + 112;
    for n in [0, 1, 13] {
        put32(&mut b, dirs + n * 8, 0);
        put32(&mut b, dirs + n * 8 + 4, 0);
    }
    let i = parse(&b);
    assert!(i.exports.is_empty() && i.imports.is_empty());
    assert!(i.exports_complete && i.imports_complete);
}
#[test]
fn corrupt_rva_is_reported_without_false_comparison() {
    let mut b = fixture(0x8664);
    put32(&mut b, raw(0x1100) + 28, 0xfffffff0);
    let i = parse(&b);
    assert!(!i.exports_complete);
    assert!(!i.warnings.is_empty());
    let good = parse(&fixture(0x8664));
    let r = dlldiff::core::comparator::compare(&good, &i);
    assert!(r.exports.is_empty());
    assert!(r.warnings.iter().any(|w| w.contains("skipped")));
}
#[test]
fn malformed_import_and_duplicate_name() {
    let mut b = fixture(0x8664);
    put32(&mut b, raw(0x1300) + 12, 0xfffffff0);
    let i = parse(&b);
    assert!(!i.imports_complete);
    let mut b = fixture(0x8664);
    put32(&mut b, raw(0x1160) + 8, 0x11a0);
    assert!(!parse(&b).exports_complete);
}
#[test]
fn oversized_file_and_cancellation() {
    let dir = std::env::temp_dir(); // File lives under the project's target directory.
    let _ = dir;
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("test-files");
    std::fs::create_dir_all(&folder).unwrap();
    let path = folder.join("oversized-test.dll");
    let f = std::fs::File::create(&path).unwrap();
    f.set_len(MAX_FILE_BYTES + 1).unwrap();
    drop(f);
    let result = analyze(&path, &AtomicBool::new(false));
    std::fs::remove_file(&path).unwrap();
    assert!(matches!(result, Err(AnalysisError::TooLarge(_))));
    let path = folder.join("cancel-test.dll");
    std::fs::write(&path, fixture(0x14c)).unwrap();
    let result = analyze(&path, &AtomicBool::new(true));
    std::fs::remove_file(path).unwrap();
    assert!(matches!(result, Err(AnalysisError::Cancelled)));
}
#[cfg(windows)]
#[test]
fn real_windows_dll_is_read_without_loading() {
    let path = Path::new(r"C:\Windows\System32\kernel32.dll");
    let i = analyze(path, &AtomicBool::new(false)).unwrap();
    assert!(i.exports_complete, "{:?}", i.warnings);
    assert!(!i.exports.is_empty());
    assert!(i.imports_complete, "{:?}", i.warnings);
}
