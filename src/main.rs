#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
mod app;
#[cfg(test)]
mod app_tests;
mod ui;

fn main() -> eframe::Result<()> {
    let log_file = std::env::var_os("LOCALAPPDATA").and_then(|p| {
        let dir = std::path::PathBuf::from(p).join("DllDiff");
        std::fs::create_dir_all(&dir).ok()?;
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(dir.join("dlldiff.log"))
            .ok()
    });
    if let Some(file) = log_file {
        let _ = tracing_subscriber::fmt()
            .with_target(false)
            .with_ansi(false)
            .with_writer(file)
            .try_init();
    } else {
        let _ = tracing_subscriber::fmt().with_target(false).try_init();
    }
    tracing::info!("Starting DllDiff {}", env!("CARGO_PKG_VERSION"));
    #[cfg(feature = "screenshots")]
    let initial_size = if std::env::var_os("DLLDIFF_CAPTURE_COMPACT").is_some() {
        [760., 520.]
    } else if std::env::var_os("DLLDIFF_CAPTURE_WIDE").is_some() {
        [1920., 1080.]
    } else {
        [1180., 780.]
    };
    #[cfg(not(feature = "screenshots"))]
    let initial_size = [1180., 780.];
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(initial_size)
            .with_min_inner_size([760., 520.])
            .with_title("DllDiff")
            .with_icon(egui::IconData {
                rgba: include_bytes!("../assets/icon.rgba").to_vec(),
                width: 64,
                height: 64,
            }),
        ..Default::default()
    };
    eframe::run_native(
        "DllDiff",
        options,
        Box::new(|cc| Ok(Box::new(app::App::new(&cc.egui_ctx)))),
    )
}
