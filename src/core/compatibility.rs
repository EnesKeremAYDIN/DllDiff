use super::models::*;

pub fn assess(
    exports: &[ExportChange],
    imports: &[ImportChange],
    old_arch: &Architecture,
    new_arch: &Architecture,
) -> Vec<Risk> {
    let mut risks = Vec::new();
    if old_arch != new_arch {
        risks.push(Risk {
            level: RiskLevel::High,
            kind: ChangeKind::ArchitectureChanged,
            subject: "Machine type".into(),
            explanation: format!("Architecture changed from {old_arch} to {new_arch}"),
            rationale: "A process normally requires a DLL matching its machine architecture."
                .into(),
        });
    }
    for e in exports {
        for kind in &e.kinds {
            let (level, explanation, rationale) = match kind {
                ChangeKind::Removed => (
                    RiskLevel::High,
                    "Export removed",
                    "Consumers using this name or ordinal may fail to resolve it.",
                ),
                ChangeKind::Added => (
                    RiskLevel::Low,
                    "Export added",
                    "A new access point usually preserves existing names.",
                ),
                ChangeKind::OrdinalChanged => (
                    RiskLevel::Medium,
                    "Ordinal changed",
                    "Consumers importing by ordinal may resolve a different function or fail.",
                ),
                ChangeKind::ForwarderChanged => (
                    RiskLevel::Medium,
                    "Forwarder changed",
                    "Resolution or behavior may depend on a different target.",
                ),
                ChangeKind::AliasChanged => (
                    RiskLevel::Low,
                    "Export aliases changed",
                    "The names associated with this export slot differ. Removed names are reported separately.",
                ),
                _ => continue,
            };
            risks.push(Risk {
                level,
                kind: kind.clone(),
                subject: e.key.clone(),
                explanation: explanation.into(),
                rationale: rationale.into(),
            });
        }
    }
    for i in imports
        .iter()
        .filter(|i| i.status != Status::Unchanged && i.import.symbol == ImportSymbol::Library)
    {
        risks.push(Risk {
            level: if i.status == Status::Added {
                RiskLevel::Medium
            } else {
                RiskLevel::Low
            },
            kind: ChangeKind::ImportChanged,
            subject: i.import.library.clone(),
            explanation: format!("{:?} dependency", i.status),
            rationale:
                "Dependency changes can affect deployment; they do not prove a consumer ABI break."
                    .into(),
        });
    }
    let added_libraries: std::collections::BTreeSet<_> = imports
        .iter()
        .filter(|i| i.status == Status::Added && i.import.symbol == ImportSymbol::Library)
        .map(|i| (i.import.library.clone(), i.import.delay))
        .collect();
    let changed_libraries: std::collections::BTreeSet<_> = imports
        .iter()
        .filter(|i| i.status == Status::Added && i.import.symbol != ImportSymbol::Library)
        .map(|i| (i.import.library.clone(), i.import.delay))
        .collect();
    for (library, delay) in changed_libraries.difference(&added_libraries) {
        risks.push(Risk {level:RiskLevel::Medium,kind:ChangeKind::ImportChanged,subject:library.clone(),
            explanation:format!("New {} imports from {library}",if *delay {"delay"} else {"normal"}),
            rationale:"New imported symbols may require a newer dependency at runtime. This does not establish an ABI break.".into()});
    }
    risks
}
