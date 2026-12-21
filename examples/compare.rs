use dlldiff::core::{comparator, pe_parser, report};
use std::{path::Path, sync::atomic::AtomicBool};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if !(2..=3).contains(&args.len()) {
        return Err("Usage: compare <old.dll> <new.dll> [report.json]".into());
    }
    let cancel = AtomicBool::new(false);
    let old = pe_parser::analyze(Path::new(&args[0]), &cancel)?;
    let new = pe_parser::analyze(Path::new(&args[1]), &cancel)?;
    let result = comparator::compare(&old, &new);
    println!("{:?}", result.summary);
    for warning in &result.warnings {
        eprintln!("Warning: {warning}");
    }
    if let Some(path) = args.get(2) {
        report::save(&result, Path::new(path))?;
    }
    Ok(())
}
