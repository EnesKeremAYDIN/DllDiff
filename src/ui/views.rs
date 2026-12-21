use super::{components as c, theme::Palette};
use crate::app::{App, Page, ResultTab};
use dlldiff::{
    core::models::*,
    storage::{self, Theme},
};
use egui::{RichText, Ui};
use egui_extras::{Column, TableBuilder};
use std::collections::BTreeSet;

pub fn dashboard(ui: &mut Ui, app: &mut App, p: Palette) {
    c::heading(
        ui,
        p,
        "Workspace",
        "Dashboard",
        "A workspace for static Windows DLL analysis.",
    );
    let width = ui.available_width();
    c::card(ui, p, |ui| {
        ui.set_min_width((width - 34.).max(0.));
        let wide = width > 620.;
        ui.horizontal_top(|ui| {
            let text_width=if wide {width-250.}else{width-40.};
            ui.allocate_ui_with_layout(egui::vec2(text_width,112.),egui::Layout::top_down(egui::Align::LEFT),|ui| {
                ui.set_min_width(text_width);
                ui.label(RichText::new("DLL COMPARISON").size(10.).strong().color(p.accent));
                ui.label(RichText::new("Compare with confidence").size(23.).strong().color(p.text));
                ui.label(RichText::new("Inspect exports, dependencies and compatibility risks across DLL versions.").color(p.muted));
                ui.add_space(5.);
                if c::primary(ui,p,"Start comparison",true) {app.page=Page::Compare;}
            });
            if wide {c::diagram(ui,p);}
        });
    });
    ui.add_space(18.);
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
    ui.columns(3, |cols| {
        for (col, (label, value)) in cols.iter_mut().zip(metrics) {
            let w = col.available_width();
            c::card(col, p, |ui| {
                ui.set_min_width((w - 34.).max(0.));
                ui.label(RichText::new(label).size(12.).color(p.muted));
                ui.label(RichText::new(value).size(27.).strong().color(p.accent));
            });
        }
    });
    ui.add_space(18.);
    ui.label(RichText::new("Recent analyses").size(19.).strong());
    ui.add_space(6.);
    if app.state.history.is_empty() {
        c::card(ui, p, |ui| {
            ui.set_min_width((width - 34.).max(0.));
            ui.label(RichText::new("No analyses yet").size(17.).strong());
            ui.label(RichText::new("Your completed comparisons will appear here.").color(p.muted));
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
    ui.label(RichText::new("Recently used files").size(19.).strong());
    if files.is_empty() {
        ui.label(RichText::new("No files used yet.").color(p.muted));
    }
    for f in files {
        ui.label(RichText::new(format!("{}  /  {}", f.name, f.architecture)).color(p.muted))
            .on_hover_text(f.path);
    }
}
fn history_card(ui: &mut Ui, app: &mut App, p: Palette, h: &storage::HistoryItem) {
    c::card(ui, p, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(format!("{}  /  {}", h.old.name, h.new.name))
                    .strong()
                    .color(p.text),
            );
            if ui.button("Open report").clicked() {
                app.open_history(h.id.clone(), ui.ctx());
            }
        });
        ui.label(
            RichText::new(format!(
                "{}  |  {} added  |  {} removed  |  {} changed",
                stamp(h.timestamp),
                h.summary.added,
                h.summary.removed,
                h.summary.changed
            ))
            .size(12.)
            .color(p.muted),
        );
    });
    ui.add_space(4.);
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
pub fn compare(ui: &mut Ui, app: &mut App, p: Palette, ctx: &egui::Context) {
    c::heading(
        ui,
        p,
        "Workspace",
        "Compare DLL",
        "Select two Windows DLLs or drop them onto the file cards.",
    );
    if ui.available_width() > 720. {
        ui.columns(2, |cols| {
            file_card(&mut cols[0], app, p, 0, ctx);
            file_card(&mut cols[1], app, p, 1, ctx);
        });
    } else {
        file_card(ui, app, p, 0, ctx);
        ui.add_space(8.);
        file_card(ui, app, p, 1, ctx);
    }
    ui.add_space(14.);
    ui.horizontal(|ui| {
        if c::primary(ui, p, "Run comparison", app.can_compare()) {
            app.start_compare(ctx);
        }
        if app.comparing {
            ui.spinner();
            ui.label("Comparing export and import tables...");
            if ui.button("Cancel").clicked() {
                app.cancel_compare();
            }
        }
    });
    ui.add_space(10.);
    ui.label(
        RichText::new("Files are read as data and are never loaded or executed.")
            .color(p.muted)
            .size(12.),
    );
}
fn file_card(ui: &mut Ui, app: &mut App, p: Palette, slot: usize, ctx: &egui::Context) {
    let start = ui.cursor().min;
    c::card(ui, p, |ui| {
        ui.set_min_width(ui.available_width().min(450.));
        ui.label(
            RichText::new(if slot == 0 {
                "01  /  BASELINE"
            } else {
                "02  /  CANDIDATE"
            })
            .size(10.)
            .strong()
            .color(p.accent),
        );
        ui.label(
            RichText::new(if slot == 0 { "Old DLL" } else { "New DLL" })
                .size(20.)
                .strong(),
        );
        ui.add_space(5.);
        if ui
            .button(if app.slots[slot].path.is_some() {
                "Change file..."
            } else {
                "Browse files..."
            })
            .clicked()
        {
            app.pick(slot, ctx);
        }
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
        } else if let Some(e) = &s.error {
            ui.label(RichText::new(e).color(p.red));
        } else if let Some(i) = &s.image {
            ui.label(RichText::new(&i.info.name).strong());
            ui.label(RichText::new(&i.info.path).size(12.).color(p.muted))
                .on_hover_text(&i.info.path);
            ui.label(
                RichText::new(format!(
                    "{}  |  {}  |  {} bytes",
                    i.info.architecture, i.info.pe_format, i.info.size
                ))
                .size(12.),
            );
            ui.label(
                RichText::new(format!("SHA-256  {}", i.info.sha256))
                    .monospace()
                    .size(10.)
                    .color(p.muted),
            );
            header_details(ui, &i.info, p);
            if !i.warnings.is_empty() {
                ui.label(RichText::new("Parser warnings present").color(p.amber));
            }
        } else {
            ui.label(RichText::new("Drop a .dll here").color(p.muted));
        }
    });
    app.card_rects[slot] = egui::Rect::from_min_max(
        start,
        egui::pos2(ui.max_rect().right(), ui.min_rect().bottom()),
    )
    .intersect(ctx.content_rect());
}
pub fn history(ui: &mut Ui, app: &mut App, p: Palette, _ctx: &egui::Context) {
    c::heading(
        ui,
        p,
        "Workspace",
        "Analysis history",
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
    c::card(ui, p, |ui| {
        ui.label(RichText::new("Appearance").size(18.).strong());
        ui.label(RichText::new("Theme applies immediately and is saved locally.").color(p.muted));
        ui.horizontal(|ui| {
            if ui
                .selectable_label(matches!(app.state.theme, Theme::Dark), "Dark")
                .clicked()
            {
                app.set_theme(Theme::Dark, ctx);
            }
            if ui
                .selectable_label(matches!(app.state.theme, Theme::Light), "Light")
                .clicked()
            {
                app.set_theme(Theme::Light, ctx);
            }
        });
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
    c::card(ui, p, |ui| {
        c::pill(ui, "OFFLINE  /  STATIC ANALYSIS", p.accent);
        ui.label(
            RichText::new(format!("DllDiff  v{}", env!("CARGO_PKG_VERSION")))
                .size(20.)
                .strong(),
        );
        ui.label("An offline developer tool for comparing PE structures and access points.");
        ui.add_space(8.);
        ui.label(
            RichText::new("Static analysis limitations")
                .strong()
                .color(p.accent),
        );
        ui.label("Export tables cannot establish function signatures, calling conventions or actual ABI compatibility. Review changes with the library documentation and integration tests.");
        ui.add_space(8.);
        ui.label(RichText::new("DLL files are never executed. MIT License.").color(p.muted));
    });
}
fn status_color(p: Palette, s: Status) -> egui::Color32 {
    match s {
        Status::Added => p.green,
        Status::Removed => p.red,
        Status::Changed => p.amber,
        Status::Unchanged => p.muted,
    }
}
fn risk_color(p: Palette, r: RiskLevel) -> egui::Color32 {
    match r {
        RiskLevel::High => p.red,
        RiskLevel::Medium => p.amber,
        RiskLevel::Low => p.green,
    }
}
fn symbol(s: &ImportSymbol) -> String {
    match s {
        ImportSymbol::Library => "[dependency]".into(),
        ImportSymbol::Name(n) => n.clone(),
        ImportSymbol::Ordinal(n) => format!("#{n}"),
        ImportSymbol::Unresolved(n) => format!("Unresolved: {n}"),
    }
}
fn stat(ui: &mut Ui, p: Palette, label: &str, value: usize, color: egui::Color32, width: f32) {
    egui::Frame::new()
        .fill(p.panel)
        .stroke(egui::Stroke::new(1_f32, p.line))
        .corner_radius(9)
        .inner_margin(egui::Margin::same(9))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.set_min_width(width.max(54.) - 18.);
                ui.label(
                    RichText::new(value.to_string())
                        .size(21.)
                        .strong()
                        .color(color),
                );
                ui.label(RichText::new(label).size(11.).color(p.muted));
            });
        });
}
pub fn results(ui: &mut Ui, app: &mut App, p: Palette) {
    let Some(r) = app.report.clone() else {
        app.page = Page::Compare;
        return;
    };
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new("Analysis results").size(27.).strong());
        if ui.button("Save JSON...").clicked()
            && let Some(path) = rfd::FileDialog::new()
                .add_filter("JSON", &["json"])
                .set_file_name("dlldiff-report.json")
                .save_file()
        {
            app.export_report(path, ui.ctx());
        }
        if ui.button("New comparison").clicked() {
            app.page = Page::Compare;
        }
    });
    ui.label(RichText::new(format!("{}  /  {}", r.old.name, r.new.name)).color(p.muted));
    ui.add_space(4.);
    let w = ((ui.available_width() - 50.) / 6.).max(70.);
    ui.horizontal_wrapped(|ui| {
        for (label, n, col) in [
            ("Added", r.summary.added, p.green),
            ("Removed", r.summary.removed, p.red),
            ("Changed", r.summary.changed, p.amber),
            ("Unchanged", r.summary.unchanged, p.muted),
            ("High risk", r.summary.high_risk, p.red),
            ("Medium risk", r.summary.medium_risk, p.amber),
        ] {
            stat(ui, p, label, n, col, w);
        }
    });
    if !r.warnings.is_empty() {
        egui::CollapsingHeader::new(format!("Parser warnings ({})", r.warnings.len())).show(
            ui,
            |ui| {
                for w in &r.warnings {
                    ui.label(RichText::new(w).color(p.amber));
                }
            },
        );
    }
    ui.horizontal(|ui| {
        ui.selectable_value(&mut app.tab, ResultTab::Exports, "Exports");
        ui.selectable_value(&mut app.tab, ResultTab::Imports, "Imports");
    });
    ui.separator();
    match app.tab {
        ResultTab::Exports => exports(ui, app, p, &r),
        ResultTab::Imports => imports(ui, app, p, &r),
    }
}
fn exports(ui: &mut Ui, app: &mut App, p: Palette, r: &Report) {
    ui.horizontal_wrapped(|ui| {
        ui.add(
            egui::TextEdit::singleline(&mut app.search)
                .hint_text("Search exports...")
                .desired_width(150.),
        );
        egui::ComboBox::from_id_salt("status")
            .selected_text(format!("Status: {}", app.status_filter))
            .show_ui(ui, |ui| {
                for s in ["All", "Added", "Removed", "Changed", "Unchanged"] {
                    ui.selectable_value(&mut app.status_filter, s.into(), s);
                }
            });
        egui::ComboBox::from_id_salt("risk")
            .selected_text(format!("Risk: {}", app.risk_filter))
            .show_ui(ui, |ui| {
                for s in ["All", "High", "Medium", "Low"] {
                    ui.selectable_value(&mut app.risk_filter, s.into(), s);
                }
            });
        egui::ComboBox::from_id_salt("sort")
            .selected_text(format!("Sort: {}", app.sort))
            .show_ui(ui, |ui| {
                for s in ["Name", "Status", "Ordinal"] {
                    ui.selectable_value(&mut app.sort, s.into(), s);
                }
            });
    });
    let key = (
        app.search.clone(),
        app.status_filter.clone(),
        app.risk_filter.clone(),
        app.sort.clone(),
    );
    if app.filter_key.as_ref() != Some(&key) {
        let search = app.search.to_lowercase();
        app.filtered = r
            .exports
            .iter()
            .enumerate()
            .filter(|(_, e)| {
                e.key.to_lowercase().contains(&search)
                    && (app.status_filter == "All"
                        || format!("{:?}", e.status) == app.status_filter)
                    && (app.risk_filter == "All"
                        || app
                            .risk_by_key
                            .get(&e.key)
                            .is_some_and(|v| format!("{v:?}") == app.risk_filter))
            })
            .map(|(i, _)| i)
            .collect();
        match app.sort.as_str() {
            "Status" => app
                .filtered
                .sort_by_key(|i| format!("{:?}", r.exports[*i].status)),
            "Ordinal" => app.filtered.sort_by_key(|i| {
                r.exports[*i]
                    .new
                    .as_ref()
                    .or(r.exports[*i].old.as_ref())
                    .map(|e| e.ordinal)
            }),
            _ => app
                .filtered
                .sort_by(|a, b| r.exports[*a].key.cmp(&r.exports[*b].key)),
        }
        app.filter_key = Some(key);
    }
    let height = (ui.available_height() - 150.).max(100.);
    TableBuilder::new(ui)
        .striped(true)
        .resizable(true)
        .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
        .column(Column::initial(95.).at_least(70.))
        .column(Column::remainder().at_least(110.))
        .column(Column::initial(65.).at_least(50.))
        .column(Column::initial(80.).at_least(55.))
        .min_scrolled_height(0.)
        .max_scroll_height(height)
        .header(28., |mut h| {
            for s in ["Status", "Export", "Ordinal", "Risk"] {
                h.col(|ui| {
                    ui.strong(s);
                });
            }
        })
        .body(|body| {
            body.rows(25., app.filtered.len(), |mut row| {
                let index = app.filtered[row.index()];
                let e = &r.exports[index];
                row.set_selected(app.selected == Some(index));
                row.col(|ui| {
                    if ui
                        .selectable_label(
                            app.selected == Some(index),
                            RichText::new(format!("{:?}", e.status))
                                .color(status_color(p, e.status)),
                        )
                        .clicked()
                    {
                        app.selected = Some(index);
                    }
                });
                row.col(|ui| {
                    if ui
                        .selectable_label(app.selected == Some(index), &e.key)
                        .clicked()
                    {
                        app.selected = Some(index);
                    }
                });
                row.col(|ui| {
                    ui.label(
                        e.new
                            .as_ref()
                            .or(e.old.as_ref())
                            .map(|x| x.ordinal.to_string())
                            .unwrap_or_default(),
                    );
                });
                row.col(|ui| {
                    if let Some(risk) = app.risk_by_key.get(&e.key) {
                        ui.label(RichText::new(format!("{risk:?}")).color(risk_color(p, *risk)));
                    } else {
                        ui.label("-");
                    }
                });
            });
        });
    if let Some(e) = app.selected.and_then(|i| r.exports.get(i)) {
        c::card(ui, p, |ui| {
            ui.label(RichText::new(&e.key).size(16.).strong());
            for (label, v) in [("Old", &e.old), ("New", &e.new)] {
                let details = v
                    .as_ref()
                    .map(|x| {
                        format!(
                            "ordinal {} | RVA 0x{:X} | {} | names: {}",
                            x.ordinal,
                            x.rva,
                            x.forwarder.as_deref().unwrap_or("direct"),
                            if x.names.is_empty() {
                                "(ordinal only)".into()
                            } else {
                                x.names.iter().cloned().collect::<Vec<_>>().join(", ")
                            }
                        )
                    })
                    .unwrap_or_else(|| "absent".into());
                ui.label(
                    RichText::new(format!("{label}: {details}"))
                        .size(12.)
                        .color(p.muted),
                );
            }
            for risk in r.risks.iter().filter(|risk| risk.subject == e.key) {
                ui.label(
                    RichText::new(format!(
                        "{:?}: {} - {}",
                        risk.level, risk.explanation, risk.rationale
                    ))
                    .size(12.)
                    .color(risk_color(p, risk.level)),
                );
            }
        });
    } else {
        ui.label(
            RichText::new("Select an export to inspect its details.")
                .size(12.)
                .color(p.muted),
        );
    }
}
fn imports(ui: &mut Ui, app: &mut App, p: Palette, r: &Report) {
    ui.add(
        egui::TextEdit::singleline(&mut app.import_search)
            .hint_text("Search library or function..."),
    );
    if app.import_filter_key.as_ref() != Some(&app.import_search) {
        let q = app.import_search.to_lowercase();
        app.import_filtered = r
            .imports
            .iter()
            .enumerate()
            .filter(|(_, i)| {
                q.is_empty()
                    || i.import.library.to_lowercase().contains(&q)
                    || symbol(&i.import.symbol).to_lowercase().contains(&q)
            })
            .map(|(index, _)| index)
            .collect();
        app.import_filter_key = Some(app.import_search.clone());
    }
    let height = (ui.available_height() - 145.).max(100.);
    TableBuilder::new(ui)
        .striped(true)
        .column(Column::initial(95.))
        .column(Column::remainder())
        .column(Column::remainder())
        .column(Column::initial(65.))
        .max_scroll_height(height)
        .header(28., |mut h| {
            for s in ["Status", "Library", "Symbol", "Type"] {
                h.col(|ui| {
                    ui.strong(s);
                });
            }
        })
        .body(|body| {
            body.rows(25., app.import_filtered.len(), |mut row| {
                let index = app.import_filtered[row.index()];
                let i = &r.imports[index];
                row.set_selected(app.import_selected == Some(index));
                row.col(|ui| {
                    if ui
                        .selectable_label(
                            app.import_selected == Some(index),
                            RichText::new(format!("{:?}", i.status))
                                .color(status_color(p, i.status)),
                        )
                        .clicked()
                    {
                        app.import_selected = Some(index);
                    }
                });
                row.col(|ui| {
                    if ui
                        .selectable_label(app.import_selected == Some(index), &i.import.library)
                        .clicked()
                    {
                        app.import_selected = Some(index);
                    }
                });
                row.col(|ui| {
                    ui.label(symbol(&i.import.symbol));
                });
                row.col(|ui| {
                    ui.label(if i.import.delay { "Delay" } else { "Normal" });
                });
            });
        });
    if let Some(i) = app.import_selected.and_then(|i| r.imports.get(i)) {
        c::card(ui, p, |ui| {
            ui.strong(format!(
                "{} / {}",
                i.import.library,
                symbol(&i.import.symbol)
            ));
            ui.label(format!(
                "Status: {:?}  |  {}",
                i.status,
                if i.import.delay {
                    "Delay import"
                } else {
                    "Normal import"
                }
            ));
            let name = format!("{} / {}", i.import.library, symbol(&i.import.symbol));
            ui.label(
                RichText::new(format!(
                    "Old: {}  |  New: {}",
                    if i.status == Status::Added {
                        "absent"
                    } else {
                        &name
                    },
                    if i.status == Status::Removed {
                        "absent"
                    } else {
                        &name
                    }
                ))
                .size(12.)
                .color(p.muted),
            );
            for risk in r
                .risks
                .iter()
                .filter(|risk| risk.subject == i.import.library)
            {
                ui.label(
                    RichText::new(format!(
                        "{:?}: {} - {}",
                        risk.level, risk.explanation, risk.rationale
                    ))
                    .size(12.)
                    .color(risk_color(p, risk.level)),
                );
            }
        });
    }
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
