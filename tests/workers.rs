use dlldiff::{
    core::models::Report,
    workers::analysis_worker::{self as worker, Event},
};
use std::{
    path::PathBuf,
    sync::{Arc, atomic::AtomicBool, mpsc},
    time::Duration,
};

#[test]
fn background_load_and_json_export() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let (tx, rx) = mpsc::channel();
    let context = egui::Context::default();
    worker::load(
        0,
        1,
        root.join("examples/fixtures/old.dll"),
        Arc::new(AtomicBool::new(false)),
        tx.clone(),
        context.clone(),
    );
    let image = loop {
        match rx
            .recv_timeout(Duration::from_secs(10))
            .expect("worker timed out")
        {
            Event::Progress { .. } => continue,
            Event::Loaded {
                slot: 0,
                generation: 1,
                result,
            } => break result.unwrap(),
            other => panic!("Unexpected event: {other:?}"),
        }
    };
    let report = dlldiff::core::comparator::compare(&image, &image);
    let folder = root.join("target/test-files");
    std::fs::create_dir_all(&folder).unwrap();
    let path = folder.join("worker-report.json");
    worker::save_report(Arc::new(report), path.clone(), tx, context);
    match rx
        .recv_timeout(Duration::from_secs(10))
        .expect("export timed out")
    {
        Event::Saved(Ok(_)) => {}
        other => panic!("Unexpected event: {other:?}"),
    }
    let result: Report = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert_eq!(result.summary.changed, 0);
    std::fs::remove_file(path).unwrap();
}
