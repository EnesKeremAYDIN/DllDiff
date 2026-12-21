mod support;
use dlldiff::core::{comparator, models::*, pe_parser::parse_bytes, report};
use std::{path::Path, sync::atomic::AtomicBool};
fn image() -> Image {
    parse_bytes(&support::fixture(0x8664), Path::new("test.dll")).unwrap()
}
#[test]
fn identical_and_rva_relocation() {
    let a = image();
    let mut b = a.clone();
    b.exports[0].rva += 42;
    let r = comparator::compare(&a, &b);
    assert_eq!(r.summary.added, 0);
    assert_eq!(r.summary.removed, 0);
    assert_eq!(r.summary.changed, 0);
    assert!(r.risks.is_empty());
    assert!(r.imports.iter().all(|i| i.status == Status::Unchanged));
}
#[test]
fn additions_removals_ordinals_forwarders_and_aliases() {
    let a = image();
    let mut b = a.clone();
    b.exports[0].names.remove("Alias");
    b.exports[0].ordinal = 20;
    b.exports[1].forwarder = Some("OTHER.New".into());
    b.exports.retain(|e| e.ordinal != 7);
    b.exports.push(Export {
        ordinal: 30,
        names: ["New".to_string()].into_iter().collect(),
        rva: 0x1888,
        forwarder: None,
    });
    let r = comparator::compare(&a, &b);
    let find = |s: &str| r.exports.iter().find(|e| e.key == s).unwrap();
    assert_eq!(find("Alias").status, Status::Removed);
    assert_eq!(find("New").status, Status::Added);
    assert_eq!(find("#7").status, Status::Removed);
    assert!(find("Alpha").kinds.contains(&ChangeKind::OrdinalChanged));
    assert!(find("Alpha").kinds.contains(&ChangeKind::AliasChanged));
    assert!(
        find("Forward")
            .kinds
            .contains(&ChangeKind::ForwarderChanged)
    );
    assert!(
        r.risks
            .iter()
            .any(|x| x.subject == "Alias" && x.level == RiskLevel::High)
    );
    assert!(
        r.risks
            .iter()
            .any(|x| x.subject == "Forward" && x.level == RiskLevel::Medium)
    );
}
#[test]
fn ordinal_only_to_named_and_back() {
    let a = image();
    let mut b = a.clone();
    b.exports[2].names.insert("Named".into());
    let r = comparator::compare(&a, &b);
    assert_eq!(
        r.exports.iter().find(|x| x.key == "#7").unwrap().status,
        Status::Changed
    );
    assert_eq!(
        r.exports.iter().find(|x| x.key == "Named").unwrap().status,
        Status::Added
    );
    let r = comparator::compare(&b, &a);
    assert_eq!(
        r.exports.iter().find(|x| x.key == "Named").unwrap().status,
        Status::Removed
    );
    assert_eq!(
        r.exports.iter().find(|x| x.key == "#7").unwrap().status,
        Status::Changed
    );
}
#[test]
fn imports_and_architecture() {
    let a = image();
    let mut b = a.clone();
    b.info.architecture = Architecture::X86;
    b.imports
        .retain(|x| x.library != "user32.dll" && x.symbol != ImportSymbol::Ordinal(17));
    b.imports.push(Import {
        library: "new.dll".into(),
        symbol: ImportSymbol::Library,
        delay: false,
    });
    b.imports.push(Import {
        library: "new.dll".into(),
        symbol: ImportSymbol::Ordinal(9),
        delay: false,
    });
    let r = comparator::compare(&a, &b);
    assert!(
        r.imports
            .iter()
            .any(|i| i.import.library == "user32.dll" && i.status == Status::Removed)
    );
    assert!(
        r.imports
            .iter()
            .any(|i| i.import.symbol == ImportSymbol::Ordinal(9) && i.status == Status::Added)
    );
    assert!(
        r.risks
            .iter()
            .any(|i| i.kind == ChangeKind::ArchitectureChanged && i.level == RiskLevel::High)
    );
}
#[test]
fn same_name_different_ordinal_and_unresolved() {
    let a = image();
    let mut b = a.clone();
    b.exports[0].ordinal = 55;
    b.imports_complete = false;
    let r = comparator::compare(&a, &b);
    assert!(
        r.exports
            .iter()
            .find(|x| x.key == "Alpha")
            .unwrap()
            .kinds
            .contains(&ChangeKind::OrdinalChanged)
    );
    assert!(r.imports.is_empty());
    assert!(
        r.warnings
            .iter()
            .any(|s| s.contains("Import comparison skipped"))
    );
}
#[test]
fn cancellation_and_json_roundtrip() {
    let a = image();
    assert!(comparator::compare_cancellable(&a, &a, &AtomicBool::new(true)).is_none());
    let r = comparator::compare(&a, &a);
    let json = serde_json::to_string_pretty(&r).unwrap();
    let decoded: Report = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded.old.sha256, decoded.new.sha256);
    assert_eq!(decoded.summary.changed, 0);
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/test-files");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("report-test.json");
    report::save(&r, &path).unwrap();
    let bytes = std::fs::read(&path).unwrap();
    let _: Report = serde_json::from_slice(&bytes).unwrap();
    std::fs::remove_file(path).unwrap();
    assert!(report::save(&r, &dir.join("missing").join("report.json")).is_err());
}
#[test]
fn empty_tables_and_warning_metadata() {
    let mut a = image();
    a.exports.clear();
    a.imports.clear();
    a.info.path = "unavailable".into();
    let r = comparator::compare(&a, &a);
    assert!(r.exports.is_empty() && r.imports.is_empty());
    let data = serde_json::to_vec(&r).unwrap();
    let decoded: Report = serde_json::from_slice(&data).unwrap();
    assert_eq!(decoded.old.path, "unavailable");
}
