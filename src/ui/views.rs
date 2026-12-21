use super::{components as c, layout as l, theme::Palette};
use crate::app::{App, Page};
use dlldiff::{
    core::models::FileInfo,
    storage::{self, Theme},
};
use egui::{Align, Layout, RichText, Ui, Vec2};
use std::collections::BTreeSet;

pub fn dashboard(ui: &mut Ui, app: &mut App, p: Palette) {
    l::bounded(ui, 1160., |ui| {
        c::heading(ui, p, "Workspace", "Dashboard", "Workspace overview");
        c::card(ui, p, |ui| {
            ui.set_width(ui.available_width());
            let wide = ui.available_width() > 540.;
            ui.horizontal_top(|ui| {
                let width = (ui.available_width() - if wide { 210. } else { 0. }).max(0.);
                ui.allocate_ui_with_layout(
                    Vec2::new(width, 130.),
                    Layout::top_down(Align::LEFT),
                    |ui| {
                        ui.set_width(width);
                        ui.label(
                            RichText::new("DLL COMPARISON")
                                .size(12.)
                                .strong()
                                .color(p.accent),
                        );
                        ui.label(RichText::new("Compare DLL versions").size(23.).strong());
                        ui.label(
                            RichText::new("Inspect exports, dependencies and compatibility risks.")
                                .color(p.muted),
                        );
                        ui.add_space(6.);
                        if c::primary(ui, p, "Start comparison", true) {
                            app.page = Page::Compare;
                        }
                    },
                );
                if wide {
                    c::diagram(ui, p);
                }
            });
        });
        ui.add_space(l::PANEL_GAP);
        let mut seen = BTreeSet::new();
        let files: Vec<_> = app
            .state
            .history
            .iter()
            .flat_map(|h| [&h.old, &h.new])
            .filter(|f| seen.insert(f.path.clone()))
            .take(6)
            .cloned()
            .collect();
        let metrics = [
            ("Total analyses", app.state.total_analyses.to_string()),
            ("Saved reports", app.state.history.len().to_string()),
            ("Recent files", files.len().to_string()),
        ];
        let width = (ui.available_width() - 2. * l::PANEL_GAP) / 3.;
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = l::PANEL_GAP;
            for (label, value) in metrics {
                ui.allocate_ui_with_layout(
                    Vec2::new(width, 0.),
                    Layout::top_down(Align::LEFT),
                    |ui| {
                        ui.set_width(width);
                        c::card(ui, p, |ui| {
                            ui.set_width(ui.available_width());
                            ui.set_min_height(52.);
                            ui.label(RichText::new(label).size(13.).color(p.muted));
                            ui.label(RichText::new(value).size(26.).strong().color(p.accent));
                        });
                    },
                );
            }
        });
        ui.add_space(20.);
        section(ui, "Recent analyses");
        if app.state.history.is_empty() {
            c::card(ui, p, |ui| {
                ui.set_width(ui.available_width());
                ui.strong("No analyses yet");
                ui.label(
                    RichText::new("Your completed comparisons will appear here.").color(p.muted),
                );
            });
        } else {
            let items = app
                .state
                .history
                .iter()
                .take(5)
                .cloned()
                .collect::<Vec<_>>();
            for h in items {
                history_card(ui, app, p, &h);
            }
        }
        ui.add_space(16.);
        section(ui, "Recently used files");
        if files.is_empty() {
            ui.label(RichText::new("No files used yet.").color(p.muted));
        }
        for f in files {
            ui.add(
                egui::Label::new(
                    RichText::new(format!("{}  /  {}", f.name, f.architecture)).color(p.muted),
                )
                .truncate(),
            )
            .on_hover_text(f.path);
        }
    });
}
fn section(ui: &mut Ui, title: &str) {
    ui.label(RichText::new(title).size(20.).strong());
    ui.add_space(8.);
}
fn stamp(t: u64) -> String {
    i64::try_from(t)
        .ok()
        .and_then(|n| time::OffsetDateTime::from_unix_timestamp(n).ok())
        .map(|d| {
            format!(
                "{:04}-{:02}-{:02} {:02}:{:02} UTC",
                d.year(),
                d.month() as u8,
                d.day(),
                d.hour(),
                d.minute()
            )
        })
        .unwrap_or_else(|| "Unknown date".into())
}
fn history_card(ui: &mut Ui, app: &mut App, p: Palette, h: &storage::HistoryItem) {
    egui::Frame::new()
        .fill(p.panel)
        .stroke(egui::Stroke::new(1.0_f32, p.line))
        .corner_radius(10)
        .inner_margin(egui::Margin::symmetric(16, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let wide = ui.available_width() >= 560.;
            let names = format!("{}  /  {}", h.old.name, h.new.name);
            let changes = format!(
                "+{}  -{}  ~{}",
                h.summary.added, h.summary.removed, h.summary.changed
            );
            let open = |ui: &mut Ui, app: &mut App| {
                if ui
                    .add_sized([100., 32.], egui::Button::new("Open report"))
                    .clicked()
                {
                    app.open_history(h.id.clone(), ui.ctx());
                }
            };
            if wide {
                ui.horizontal(|ui| {
                    let w = (ui.available_width() - 360.).max(80.);
                    ui.allocate_ui_with_layout(
                        Vec2::new(w, 32.),
                        Layout::left_to_right(Align::Center),
                        |ui| {
                            ui.set_width(w);
                            ui.add(egui::Label::new(RichText::new(&names).strong()).truncate())
                                .on_hover_text(&names);
                        },
                    );
                    ui.add_sized(
                        [145., 32.],
                        egui::Label::new(
                            RichText::new(stamp(h.timestamp)).size(12.).color(p.muted),
                        ),
                    );
                    ui.add_sized(
                        [75., 32.],
                        egui::Label::new(RichText::new(changes).color(p.muted)),
                    );
                    open(ui, app);
                });
            } else {
                ui.add(egui::Label::new(RichText::new(&names).strong()).truncate())
                    .on_hover_text(&names);
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(format!("{}  |  {}", stamp(h.timestamp), changes))
                            .size(12.)
                            .color(p.muted),
                    );
                    open(ui, app);
                });
            }
        });
    ui.add_space(4.);
}
pub fn compare(ui: &mut Ui, app: &mut App, p: Palette, ctx: &egui::Context) {
    c::heading(
        ui,
        p,
        "Workspace",
        "Compare DLL",
        "Select two Windows DLLs or drop them onto the file cards.",
    );
    if ui.available_width() >= 680. {
        l::two_columns(ui, l::PANEL_GAP, |ui, slot| {
            file_card(ui, app, p, slot, ctx)
        });
    } else {
        file_card(ui, app, p, 0, ctx);
        ui.add_space(l::PANEL_GAP);
        file_card(ui, app, p, 1, ctx);
    }
    ui.add_space(l::PANEL_GAP);
    ui.allocate_ui_with_layout(
        Vec2::new(ui.available_width(), 40.),
        Layout::right_to_left(Align::Center),
        |ui| {
            if c::primary_sized(
                ui,
                p,
                "Run comparison",
                app.can_compare(),
                Vec2::new(150., 40.),
            ) {
                app.start_compare(ctx);
            }
            if app.comparing {
                if ui
                    .add_sized([80., l::BUTTON_HEIGHT], egui::Button::new("Cancel"))
                    .clicked()
                {
                    app.cancel_compare();
                }
                ui.spinner();
            }
        },
    );
    ui.label(
        RichText::new("Files are read as data and are never loaded or executed.")
            .size(12.)
            .color(p.muted),
    );
}
fn file_card(ui: &mut Ui, app: &mut App, p: Palette, slot: usize, ctx: &egui::Context) {
    let start = ui.cursor().min;
    let width = ui.available_width();
    c::card(ui, p, |ui| {
        ui.set_width((width - 34.).max(0.));
        ui.set_min_height(150.);
        ui.label(
            RichText::new(if slot == 0 {
                "01  /  BASELINE"
            } else {
                "02  /  CANDIDATE"
            })
            .size(12.)
            .strong()
            .color(p.accent),
        );
        ui.label(
            RichText::new(if slot == 0 { "Old DLL" } else { "New DLL" })
                .size(20.)
                .strong(),
        );
        ui.add_space(8.);
        let s = &app.slots[slot];
        if s.loading {
            match s.progress {
                Some(dlldiff::core::pe_parser::ReadProgress::Reading(n, total)) if total > 0 => {
                    ui.add(
                        egui::ProgressBar::new((n as f32 / total as f32).min(1.))
                            .text("Reading file"),
                    );
                }
                _ => {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label("Parsing and hashing PE...");
                    });
                }
            }
        } else if let Some(i) = &s.image {
            ui.horizontal_wrapped(|ui| {
                ui.add(egui::Label::new(RichText::new(&i.info.name).size(18.).strong()).truncate())
                    .on_hover_text(&i.info.name);
                c::pill(ui, &i.info.architecture.to_string(), p.accent);
            });
            ui.add(
                egui::Label::new(RichText::new(&i.info.path).size(12.).color(p.muted)).truncate(),
            )
            .on_hover_text(&i.info.path);
            ui.label(format!(
                "{}  ·  {:.1} KB",
                i.info.pe_format,
                i.info.size as f64 / 1024.
            ));
            let hash = &i.info.sha256;
            let short = if hash.len() > 16 {
                format!("{}...{}", &hash[..8], &hash[hash.len() - 8..])
            } else {
                hash.clone()
            };
            ui.label(
                RichText::new(format!("SHA-256  {short}"))
                    .monospace()
                    .size(12.)
                    .color(p.muted),
            )
            .on_hover_text(hash);
            ui.push_id(("file-headers", slot), |ui| header_details(ui, &i.info, p));
            if !i.warnings.is_empty() {
                ui.label(RichText::new("Parser warnings present").color(p.amber));
            }
        } else {
            if let Some(e) = &s.error {
                ui.label(RichText::new(e).color(p.red));
            }
            egui::Frame::new()
                .fill(p.bg)
                .stroke(egui::Stroke::new(1.0_f32, p.line))
                .corner_radius(8)
                .inner_margin(12)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.set_min_height(65.);
                    ui.vertical_centered(|ui| {
                        ui.label(RichText::new("Drop a .dll here").color(p.muted));
                        if ui
                            .add_sized([120., l::BUTTON_HEIGHT], egui::Button::new("Browse files"))
                            .clicked()
                        {
                            app.pick(slot, ctx);
                        }
                    });
                });
        }
        if app.slots[slot].path.is_some() && !app.slots[slot].loading {
            ui.add_space(4.);
            if ui
                .add_sized([110., l::BUTTON_HEIGHT], egui::Button::new("Change file"))
                .clicked()
            {
                app.pick(slot, ctx);
            }
        }
    });
    app.card_rects[slot] =
        egui::Rect::from_min_max(start, egui::pos2(start.x + width, ui.min_rect().bottom()))
            .intersect(ctx.content_rect());
}
pub fn history(ui: &mut Ui, app: &mut App, p: Palette, _ctx: &egui::Context) {
    c::heading(
        ui,
        p,
        "Workspace",
        "Analysis History",
        "Open a previously saved comparison on this device.",
    );
    if app.state.history.is_empty() {
        c::card(ui, p, |ui| {
            ui.label("No saved reports yet.");
            if c::primary(ui, p, "Compare DLL", true) {
                app.page = Page::Compare;
            }
        });
        return;
    }
    let items = app.state.history.clone();
    egui::ScrollArea::vertical().show(ui, |ui| {
        if ui.available_width() >= 600. {
            egui::Frame::new()
                .inner_margin(egui::Margin::symmetric(16, 6))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        let width = (ui.available_width() - 360.).max(80.);
                        for (w, title) in [
                            (width, "Files"),
                            (145., "Date"),
                            (75., "Changes"),
                            (100., "Report"),
                        ] {
                            ui.add_sized(
                                [w, 20.],
                                egui::Label::new(
                                    RichText::new(title).size(12.).strong().color(p.muted),
                                ),
                            );
                        }
                    });
                });
        }
        for h in items {
            history_card(ui, app, p, &h);
        }
    });
}
pub fn settings(ui: &mut Ui, app: &mut App, p: Palette, ctx: &egui::Context) {
    c::heading(
        ui,
        p,
        "Preferences",
        "Settings",
        "Customize the appearance of your workspace.",
    );
    l::bounded(ui, 640., |ui| {
        c::card(ui, p, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new("Appearance").size(18.).strong());
            ui.label(
                RichText::new("Theme applies immediately and is saved locally.").color(p.muted),
            );
            ui.add_space(8.);
            ui.horizontal(|ui| {
                for (theme, label) in [(Theme::Dark, "Dark"), (Theme::Light, "Light")] {
                    let selected = matches!(
                        (app.state.theme, theme),
                        (Theme::Dark, Theme::Dark) | (Theme::Light, Theme::Light)
                    );
                    if ui
                        .add_sized(
                            [90., l::BUTTON_HEIGHT],
                            egui::Button::new(label).selected(selected),
                        )
                        .clicked()
                    {
                        app.set_theme(theme, ctx);
                    }
                }
            });
        })
    });
}
pub fn about(ui: &mut Ui, p: Palette) {
    c::heading(
        ui,
        p,
        "Product",
        "About DllDiff",
        "Windows DLL / PE Static Compatibility Analyzer",
    );
    l::bounded(ui, 640., |ui| {
        c::card(ui, p, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                c::mark(ui, p, 48.);
                ui.label(RichText::new("DllDiff").size(24.).strong());
                c::pill(ui, &format!("v{}", env!("CARGO_PKG_VERSION")), p.accent);
            });
            ui.add_space(8.);
            ui.label("An offline developer tool for comparing PE structures and access points.");
            ui.separator();
            ui.label(
                RichText::new("Static analysis limitations")
                    .size(18.)
                    .strong(),
            );
            ui.label("Export tables cannot establish function signatures, calling conventions or actual ABI compatibility. Review changes with the library documentation and integration tests.");
            ui.add_space(8.);
            ui.label(RichText::new("DLL files are never executed. MIT License.").color(p.muted));
        })
    });
}

fn header_details(ui: &mut Ui, info: &FileInfo, p: Palette) {
    let h = &info.headers;
    ui.collapsing("PE headers and sections", |ui| {
        ui.label(format!(
            "DOS: 0x{:04X}  |  PE offset: 0x{:X}  |  Signature: 0x{:08X}",
            h.dos_magic, h.pe_offset, h.signature
        ));
        ui.label(format!(
            "Machine: 0x{:04X}  |  COFF flags: 0x{:04X}  |  Timestamp: {}",
            h.machine, h.coff_characteristics, h.coff_timestamp
        ));
        ui.label(format!(
            "Optional magic: 0x{:04X}  |  Image base: 0x{:X}",
            h.optional_magic, h.image_base
        ));
        ui.label(format!(
            "Entry RVA: 0x{:X}  |  Subsystem: {}  |  DLL flags: 0x{:04X}",
            h.entry_point, h.subsystem, h.dll_characteristics
        ));
        for s in &info.sections {
            ui.label(
                egui::RichText::new(format!(
                    "{}  RVA 0x{:X}  virtual {}  raw {} @ 0x{:X}  flags 0x{:08X}",
                    s.name,
                    s.virtual_address,
                    s.virtual_size,
                    s.raw_size,
                    s.raw_offset,
                    s.characteristics
                ))
                .size(11.)
                .color(p.muted),
            );
        }
    });
}
