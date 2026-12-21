use crate::ui::{components as c, layout as l, results, theme::Palette, views};
use dlldiff::{
    core::models::{Image, Report},
    storage::{self, State, Theme},
    workers::analysis_worker::{self as worker, Event},
};
use egui::{Context, Rect};
use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, Sender},
    },
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Dashboard,
    Compare,
    Results,
    History,
    Settings,
    About,
}
#[derive(Default)]
pub struct Slot {
    pub path: Option<PathBuf>,
    pub image: Option<Arc<Image>>,
    pub error: Option<String>,
    pub loading: bool,
    pub progress: Option<dlldiff::core::pe_parser::ReadProgress>,
    generation: u64,
    cancel: Option<Arc<AtomicBool>>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResultTab {
    Exports,
    Imports,
}
pub struct App {
    pub page: Page,
    pub slots: [Slot; 2],
    pub state: State,
    pub report: Option<Arc<Report>>,
    pub tab: ResultTab,
    pub search: String,
    pub status_filter: String,
    pub risk_filter: String,
    pub sort: String,
    pub selected: Option<usize>,
    pub import_selected: Option<usize>,
    pub import_search: String,
    pub import_filtered: Vec<usize>,
    pub import_filter_key: Option<String>,
    pub filtered: Vec<usize>,
    pub filter_key: Option<(String, String, String, String)>,
    pub risk_by_key: std::collections::BTreeMap<String, dlldiff::core::models::RiskLevel>,
    pub comparing: bool,
    pub notice: Option<(bool, String)>,
    pub card_rects: [Rect; 2],
    tx: Sender<Event>,
    rx: Receiver<Event>,
    generation: u64,
    cancel: Option<Arc<AtomicBool>>,
    #[cfg(feature = "screenshots")]
    capture_frames: u32,
    #[cfg(feature = "screenshots")]
    capture_started: bool,
}
impl App {
    pub fn new(ctx: &Context) -> Self {
        let app = Self::with_state(ctx, storage::load());
        #[cfg(feature = "screenshots")]
        let mut app = app;
        #[cfg(feature = "screenshots")]
        if std::env::var("DLLDIFF_CAPTURE_THEME").as_deref() == Ok("light") {
            app.state.theme = Theme::Light;
            Palette::for_theme(Theme::Light).apply(ctx, Theme::Light);
        }
        #[cfg(feature = "screenshots")]
        if std::env::var("DLLDIFF_CAPTURE_PAGE").as_deref() == Ok("compare") {
            app.page = Page::Compare;
        }
        #[cfg(feature = "screenshots")]
        if let (Ok(a), Ok(b)) = (
            std::env::var("DLLDIFF_CAPTURE_OLD"),
            std::env::var("DLLDIFF_CAPTURE_NEW"),
        ) {
            app.page = Page::Compare;
            app.choose(0, PathBuf::from(a), ctx);
            app.choose(1, PathBuf::from(b), ctx);
        }
        app
    }
    pub(crate) fn with_state(ctx: &Context, state: State) -> Self {
        let (tx, rx) = mpsc::channel();
        Palette::for_theme(state.theme).apply(ctx, state.theme);
        Self {
            page: Page::Dashboard,
            slots: Default::default(),
            state,
            report: None,
            tab: ResultTab::Exports,
            search: String::new(),
            status_filter: "All".into(),
            risk_filter: "All".into(),
            sort: "Name".into(),
            selected: None,
            import_selected: None,
            import_search: String::new(),
            import_filtered: Vec::new(),
            import_filter_key: None,
            filtered: Vec::new(),
            filter_key: None,
            risk_by_key: Default::default(),
            comparing: false,
            notice: None,
            card_rects: [Rect::NOTHING; 2],
            tx,
            rx,
            generation: 0,
            cancel: None,
            #[cfg(feature = "screenshots")]
            capture_frames: 0,
            #[cfg(feature = "screenshots")]
            capture_started: false,
        }
    }
    fn stop_compare(&mut self) {
        if let Some(c) = self.cancel.take() {
            c.store(true, Ordering::Relaxed);
        }
        self.generation = self.generation.wrapping_add(1);
        self.comparing = false;
    }
    pub fn choose(&mut self, slot: usize, path: PathBuf, ctx: &Context) {
        self.stop_compare();
        if let Some(c) = self.slots[slot].cancel.take() {
            c.store(true, Ordering::Relaxed);
        }
        let generation = self.slots[slot].generation.wrapping_add(1);
        let cancel = Arc::new(AtomicBool::new(false));
        self.slots[slot] = Slot {
            path: Some(path.clone()),
            image: None,
            error: None,
            loading: true,
            progress: None,
            generation,
            cancel: Some(cancel.clone()),
        };
        worker::load(slot, generation, path, cancel, self.tx.clone(), ctx.clone());
    }
    pub fn pick(&mut self, slot: usize, ctx: &Context) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Windows DLL", &["dll"])
            .pick_file()
        {
            self.choose(slot, path, ctx);
        }
    }
    pub fn can_compare(&self) -> bool {
        !self.comparing && self.slots.iter().all(|s| s.image.is_some() && !s.loading)
    }
    pub fn start_compare(&mut self, ctx: &Context) {
        if !self.can_compare() {
            return;
        }
        let (Some(a), Some(b)) = (self.slots[0].image.clone(), self.slots[1].image.clone()) else {
            return;
        };
        self.stop_compare();
        let cancel = Arc::new(AtomicBool::new(false));
        self.cancel = Some(cancel.clone());
        self.comparing = true;
        worker::compare(self.generation, a, b, cancel, self.tx.clone(), ctx.clone());
    }
    pub fn cancel_compare(&mut self) {
        self.stop_compare();
        self.notice = Some((true, "Comparison cancelled.".into()));
    }
    pub fn show_report(&mut self, report: Arc<Report>) {
        self.risk_by_key.clear();
        for risk in &report.risks {
            self.risk_by_key
                .entry(risk.subject.clone())
                .and_modify(|r| *r = (*r).max(risk.level))
                .or_insert(risk.level);
        }
        self.filter_key = None;
        self.report = Some(report);
        self.page = Page::Results;
        self.tab = ResultTab::Exports;
        self.search.clear();
        self.status_filter = "All".into();
        self.risk_filter = "All".into();
        self.selected = None;
        self.import_selected = None;
        self.import_search.clear();
        self.import_filter_key = None;
    }
    pub fn export_report(&self, path: PathBuf, ctx: &Context) {
        if let Some(report) = self.report.clone() {
            worker::save_report(report, path, self.tx.clone(), ctx.clone());
        }
    }
    pub fn open_history(&mut self, id: String, ctx: &Context) {
        worker::open_history(id, self.tx.clone(), ctx.clone());
    }
    pub fn set_theme(&mut self, t: Theme, ctx: &Context) {
        self.state.theme = t;
        Palette::for_theme(t).apply(ctx, t);
        if let Err(e) = storage::save(&self.state) {
            self.notice = Some((false, format!("Settings could not be saved: {e}")));
        }
    }
    fn events(&mut self) {
        while let Ok(event) = self.rx.try_recv() {
            match event {
                Event::Progress {
                    slot,
                    generation,
                    progress,
                } if self.slots[slot].generation == generation => {
                    self.slots[slot].progress = Some(progress);
                }
                Event::Loaded {
                    slot,
                    generation,
                    result,
                } if self.slots[slot].generation == generation => {
                    let s = &mut self.slots[slot];
                    s.loading = false;
                    s.cancel = None;
                    match result {
                        Ok(i) => s.image = Some(i),
                        Err(e) => s.error = Some(e),
                    }
                }
                Event::Compared {
                    generation,
                    report,
                    history,
                } if generation == self.generation => {
                    self.comparing = false;
                    self.cancel = None;
                    if let Err(e) =
                        (*history).and_then(|h| storage::add_history(&mut self.state, h))
                    {
                        self.notice = Some((
                            false,
                            format!("Analysis succeeded. History could not be saved: {e}"),
                        ));
                    }
                    self.show_report(report);
                }
                Event::Saved(result) => match result {
                    Ok(path) => self.notice = Some((true, format!("Report saved to {path}"))),
                    Err(e) => self.notice = Some((false, e)),
                },
                Event::Opened(result) => match result {
                    Ok(r) => self.show_report(r),
                    Err(e) => self.notice = Some((false, format!("Could not open history: {e}"))),
                },
                _ => {}
            }
        }
    }
    fn drops(&mut self, ctx: &Context) {
        let (files, pos) = ctx.input(|i| {
            (
                i.raw
                    .dropped_files
                    .iter()
                    .filter_map(|f| f.path.clone())
                    .collect::<Vec<_>>(),
                i.pointer.latest_pos(),
            )
        });
        if files.is_empty() {
            return;
        }
        if !matches!(self.page, Page::Compare | Page::Results) {
            self.notice = Some((false, "Open Compare to drop DLL files.".into()));
            return;
        }
        self.page = Page::Compare;
        let target = pos
            .and_then(|p| self.card_rects.iter().position(|r| r.contains(p)))
            .unwrap_or_else(|| if self.slots[0].path.is_none() { 0 } else { 1 });
        for (n, path) in files.into_iter().take(2).enumerate() {
            self.choose((target + n) % 2, path, ctx);
        }
    }
    #[cfg(feature = "screenshots")]
    fn capture(&mut self, ctx: &Context) {
        let Ok(path) = std::env::var("DLLDIFF_CAPTURE") else {
            return;
        };
        for event in ctx.input(|i| i.events.clone()) {
            if let egui::Event::Screenshot { image, .. } = event {
                let raw: Vec<u8> = image.pixels.iter().flat_map(|p| p.to_array()).collect();
                if let Err(e) = image::save_buffer(
                    &path,
                    &raw,
                    image.size[0] as u32,
                    image.size[1] as u32,
                    image::ColorType::Rgba8,
                ) {
                    tracing::error!("Screenshot failed: {e}");
                }
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                return;
            }
        }
        let capture_compare = std::env::var("DLLDIFF_CAPTURE_PAGE").as_deref() == Ok("compare");
        if !capture_compare
            && std::env::var_os("DLLDIFF_CAPTURE_OLD").is_some()
            && self.page == Page::Compare
            && self.can_compare()
        {
            self.start_compare(ctx);
        }
        if self.page == Page::Results
            && std::env::var_os("DLLDIFF_CAPTURE_DETAILS").is_some()
            && self.selected.is_none()
        {
            self.selected = self.report.as_ref().and_then(|r| {
                r.exports
                    .iter()
                    .position(|e| e.status == dlldiff::core::models::Status::Removed)
            });
        }
        let ready = if capture_compare {
            self.slots.iter().all(|slot| !slot.loading)
        } else {
            std::env::var_os("DLLDIFF_CAPTURE_OLD").is_none() || self.page == Page::Results
        };
        if ready && !self.capture_started {
            self.capture_frames += 1;
            if self.capture_frames > 30 {
                self.capture_started = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
            }
        }
        ctx.request_repaint();
    }
}
impl eframe::App for App {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.events();
        self.drops(ctx);
        let p = Palette::for_theme(self.state.theme);
        let window_width = ctx.content_rect().width();
        let width = l::sidebar_width(window_width);
        let compact = width == l::SIDEBAR_COMPACT_WIDTH;
        egui::SidePanel::left("navigation")
            .exact_width(width)
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(p.sidebar)
                    .inner_margin(egui::Margin::symmetric(if compact { 12 } else { 16 }, 16)),
            )
            .show(ctx, |ui| {
                if compact {
                    ui.vertical_centered(|ui| {
                        c::mark(ui, p, 40.);
                    });
                    ui.add_space(32.);
                } else {
                    ui.horizontal(|ui| {
                        c::mark(ui, p, 40.);
                        ui.vertical(|ui| {
                            ui.label(
                                egui::RichText::new("DllDiff")
                                    .size(22.)
                                    .strong()
                                    .color(p.text),
                            );
                            ui.label(egui::RichText::new("PE ANALYZER").size(11.).color(p.muted));
                        });
                    });
                    ui.add_space(32.);
                    ui.label(
                        egui::RichText::new("WORKSPACE")
                            .size(11.)
                            .strong()
                            .color(p.muted),
                    );
                    ui.add_space(8.);
                }
                ui.spacing_mut().item_spacing.y = 4.;
                for (n, label, page) in [
                    (0, "Dashboard", Page::Dashboard),
                    (1, "Compare DLL", Page::Compare),
                    (2, "History", Page::History),
                    (3, "Settings", Page::Settings),
                    (4, "About", Page::About),
                ] {
                    let active =
                        self.page == page || (page == Page::Compare && self.page == Page::Results);
                    if c::nav_row(ui, p, n, label, active, compact) {
                        self.page = page;
                    }
                }
                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    if compact {
                        ui.label(
                            egui::RichText::new(concat!("v", env!("CARGO_PKG_VERSION")))
                                .size(12.)
                                .color(p.muted),
                        )
                        .on_hover_text(concat!("DllDiff v", env!("CARGO_PKG_VERSION")));
                    } else {
                        ui.label(
                            egui::RichText::new(concat!(
                                "DllDiff  /  v",
                                env!("CARGO_PKG_VERSION")
                            ))
                            .size(12.)
                            .color(p.muted),
                        );
                    }
                    ui.separator();
                });
            });
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(p.bg)
                    .inner_margin(egui::Margin::same(l::content_padding(window_width))),
            )
            .show(ctx, |ui| {
                if let Some((ok, msg)) = self.notice.clone() {
                    c::card(ui, p, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(msg).color(if ok {
                                p.green
                            } else {
                                p.red
                            }));
                            if ui.small_button("Dismiss").clicked() {
                                self.notice = None;
                            }
                        });
                    });
                    ui.add_space(8.);
                }
                match self.page {
                    Page::Dashboard => {
                        egui::ScrollArea::vertical().show(ui, |ui| views::dashboard(ui, self, p));
                    }
                    Page::Compare => {
                        egui::ScrollArea::vertical()
                            .show(ui, |ui| views::compare(ui, self, p, ctx));
                    }
                    Page::Results => results::show(ui, self, p),
                    Page::History => views::history(ui, self, p, ctx),
                    Page::Settings => views::settings(ui, self, p, ctx),
                    Page::About => views::about(ui, p),
                }
            });
        #[cfg(feature = "screenshots")]
        self.capture(ctx);
    }
}
impl Drop for App {
    fn drop(&mut self) {
        if let Some(c) = &self.cancel {
            c.store(true, Ordering::Relaxed);
        }
        for s in &self.slots {
            if let Some(c) = &s.cancel {
                c.store(true, Ordering::Relaxed);
            }
        }
    }
}
