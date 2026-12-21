use super::{compatibility::assess, models::*};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::atomic::{AtomicBool, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

// Compare named access points by name. Include ordinal access points when either
// side has an ordinal-only slot, including transitions to or from named slots.
fn export_index(exports: &[Export], ordinal_keys: &BTreeSet<u32>) -> BTreeMap<String, Export> {
    let mut index = BTreeMap::new();
    for e in exports {
        if ordinal_keys.contains(&e.ordinal) {
            index.insert(format!("ordinal:{}", e.ordinal), e.clone());
        }
        for name in &e.names {
            index.insert(format!("name:{name}"), e.clone());
        }
    }
    index
}
pub fn compare(old: &Image, new: &Image) -> Report {
    compare_cancellable(old, new, &AtomicBool::new(false)).expect("uncancelled comparison")
}
pub fn compare_cancellable(old: &Image, new: &Image, cancel: &AtomicBool) -> Option<Report> {
    let cancelled = || cancel.load(Ordering::Relaxed);
    if cancelled() {
        return None;
    }
    let mut warnings: Vec<String> = old
        .warnings
        .iter()
        .map(|w| format!("Old: {w}"))
        .chain(new.warnings.iter().map(|w| format!("New: {w}")))
        .collect();
    let mut exports = Vec::new();
    if old.exports_complete && new.exports_complete {
        let ordinal_keys: BTreeSet<_> = old
            .exports
            .iter()
            .chain(&new.exports)
            .filter(|e| e.names.is_empty())
            .map(|e| e.ordinal)
            .collect();
        let a = export_index(&old.exports, &ordinal_keys);
        let b = export_index(&new.exports, &ordinal_keys);
        let keys: BTreeSet<_> = a.keys().chain(b.keys()).collect();
        for key in keys {
            if cancelled() {
                return None;
            }
            let before = a.get(key);
            let after = b.get(key);
            let mut kinds = Vec::new();
            let status = match (before, after) {
                (None, _) => {
                    kinds.push(ChangeKind::Added);
                    Status::Added
                }
                (_, None) => {
                    kinds.push(ChangeKind::Removed);
                    Status::Removed
                }
                (Some(x), Some(y)) => {
                    if x.ordinal != y.ordinal {
                        kinds.push(ChangeKind::OrdinalChanged);
                    }
                    if x.forwarder != y.forwarder {
                        kinds.push(ChangeKind::ForwarderChanged);
                    }
                    if x.names != y.names {
                        kinds.push(ChangeKind::AliasChanged);
                    }
                    if kinds.is_empty() {
                        Status::Unchanged
                    } else {
                        Status::Changed
                    }
                }
            };
            let label = if let Some(n) = key.strip_prefix("ordinal:") {
                format!("#{n}")
            } else {
                key.strip_prefix("name:").unwrap_or(key).to_owned()
            };
            exports.push(ExportChange {
                key: label,
                status,
                kinds,
                old: before.cloned(),
                new: after.cloned(),
            });
        }
    } else {
        warnings.push(
            "Export comparison skipped because at least one export table is incomplete.".into(),
        );
    }
    let mut imports = Vec::new();
    if old.imports_complete && new.imports_complete {
        let a: BTreeSet<_> = old.imports.iter().cloned().collect();
        let b: BTreeSet<_> = new.imports.iter().cloned().collect();
        for i in a.union(&b) {
            if cancelled() {
                return None;
            }
            let status = if !a.contains(i) {
                Status::Added
            } else if !b.contains(i) {
                Status::Removed
            } else {
                Status::Unchanged
            };
            imports.push(ImportChange {
                import: i.clone(),
                status,
            });
        }
    } else {
        warnings.push(
            "Import comparison skipped because at least one import table is incomplete.".into(),
        );
    }
    let risks = assess(
        &exports,
        &imports,
        &old.info.architecture,
        &new.info.architecture,
    );
    let mut summary = Summary::default();
    for e in &exports {
        match e.status {
            Status::Added => summary.added += 1,
            Status::Removed => summary.removed += 1,
            Status::Changed => summary.changed += 1,
            Status::Unchanged => summary.unchanged += 1,
        }
    }
    summary.high_risk = risks.iter().filter(|r| r.level == RiskLevel::High).count();
    summary.medium_risk = risks
        .iter()
        .filter(|r| r.level == RiskLevel::Medium)
        .count();
    Some(Report {
        schema_version: 1,
        tool: "DllDiff".into(),
        tool_version: env!("CARGO_PKG_VERSION").into(),
        timestamp_unix_seconds: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs(),
        old: old.info.clone(),
        new: new.info.clone(),
        summary,
        exports,
        imports,
        risks,
        warnings,
    })
}
