use super::{components as c, layout as l, theme::Palette};
use crate::app::{App, Page, ResultTab};
use dlldiff::core::models::*;
use egui::{Align, Layout, RichText, Ui, Vec2};
use egui_extras::{Column, TableBuilder};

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
fn clipped(ui: &mut Ui, text: &str, color: egui::Color32) {
    ui.add(egui::Label::new(RichText::new(text).size(14.).color(color)).truncate())
        .on_hover_text(text);
}
fn button(ui: &mut Ui, p: Palette, label: &str, width: f32, primary: bool) -> bool {
    let b = egui::Button::new(RichText::new(label).size(14.).strong().color(if primary {
        if p.accent.r() < 60 {
            egui::Color32::WHITE
        } else {
            egui::Color32::from_rgb(14, 29, 47)
        }
    } else {
        p.text
    }))
    .fill(if primary { p.accent } else { p.raised })
    .corner_radius(8)
    .min_size(Vec2::new(width, l::BUTTON_HEIGHT));
    ui.add(b).clicked()
}
fn actions(ui: &mut Ui, app: &mut App, p: Palette) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.;
        if button(ui, p, "Save JSON", 110., true)
            && let Some(path) = rfd::FileDialog::new()
                .add_filter("JSON", &["json"])
                .set_file_name("dlldiff-report.json")
                .save_file()
        {
            app.export_report(path, ui.ctx());
        }
        if button(ui, p, "New comparison", 145., false) {
            app.page = Page::Compare;
        }
    });
}
fn summary(ui: &mut Ui, p: Palette, s: &Summary) {
    let items = [
        ("Added", s.added, p.green),
        ("Removed", s.removed, p.red),
        ("Changed", s.changed, p.amber),
        ("Unchanged", s.unchanged, p.muted),
        ("High risk", s.high_risk, p.red),
        ("Medium risk", s.medium_risk, p.amber),
    ];
    let columns = if ui.available_width() >= l::SUMMARY_BREAKPOINT {
        6
    } else {
        3
    };
    let gap = 12.;
    let width = (ui.available_width() - gap * (columns - 1) as f32) / columns as f32;
    let compact = ui.available_width() < 740.;
    let height = if compact { 60. } else { 76. };
    for row in items.chunks(columns) {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for &(label, value, color) in row {
                let (rect, _) =
                    ui.allocate_exact_size(Vec2::new(width, height), egui::Sense::hover());
                let painter = ui.painter();
                painter.rect_filled(rect, 10, p.panel);
                painter.rect_stroke(
                    rect,
                    10,
                    egui::Stroke::new(1.0_f32, p.line),
                    egui::StrokeKind::Inside,
                );
                painter.rect_filled(
                    egui::Rect::from_min_size(
                        rect.left_top() + Vec2::new(12., 9.),
                        Vec2::new(18., 2.),
                    ),
                    1,
                    color,
                );
                painter.text(
                    rect.left_top() + Vec2::new(12., 13.),
                    egui::Align2::LEFT_TOP,
                    value.to_string(),
                    egui::FontId::proportional(if compact { 22. } else { 26. }),
                    color,
                );
                painter.text(
                    rect.left_bottom() + Vec2::new(12., -8.),
                    egui::Align2::LEFT_BOTTOM,
                    label,
                    egui::FontId::proportional(if compact { 12. } else { 13. }),
                    p.muted,
                );
            }
        });
    }
}
fn tab_bar(ui: &mut Ui, app: &mut App, p: Palette) {
    let start = ui.cursor().min;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.;
        for (tab, label) in [
            (ResultTab::Exports, "Exports"),
            (ResultTab::Imports, "Imports"),
        ] {
            let (rect, response) =
                ui.allocate_exact_size(Vec2::new(90., 40.), egui::Sense::click());
            if response.clicked() {
                app.tab = tab;
            }
            let active = app.tab == tab;
            if response.hovered() {
                ui.painter().rect_filled(rect, 6, p.raised);
            }
            if response.has_focus() {
                ui.painter().rect_stroke(
                    rect,
                    6,
                    egui::Stroke::new(1.0_f32, p.accent),
                    egui::StrokeKind::Inside,
                );
            }
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                label,
                egui::FontId::proportional(14.),
                if active { p.accent } else { p.muted },
            );
            if active {
                ui.painter().line_segment(
                    [rect.left_bottom(), rect.right_bottom()],
                    egui::Stroke::new(2.0_f32, p.accent),
                );
            }
        }
    });
    let y = ui.min_rect().bottom();
    ui.painter().line_segment(
        [
            egui::pos2(start.x, y),
            egui::pos2(start.x + ui.available_width(), y),
        ],
        egui::Stroke::new(1.0_f32, p.line),
    );
}
pub fn show(ui: &mut Ui, app: &mut App, p: Palette) {
    if ui.available_height() < 580. {
        egui::ScrollArea::vertical()
            .id_salt("compact-results-page")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                show_content(ui, app, p, Some(340.));
            });
    } else {
        show_content(ui, app, p, None);
    }
}
fn show_content(ui: &mut Ui, app: &mut App, p: Palette, body_budget: Option<f32>) {
    let Some(r) = app.report.clone() else {
        app.page = Page::Compare;
        return;
    };
    let wide = ui.available_width() >= 580.;
    if wide {
        ui.horizontal_top(|ui| {
            let w = (ui.available_width() - 279.).max(0.);
            ui.allocate_ui_with_layout(Vec2::new(w, 0.), Layout::top_down(Align::LEFT), |ui| {
                ui.set_width(w);
                ui.label(
                    RichText::new("Analysis Results")
                        .size(30.)
                        .strong()
                        .color(p.text),
                );
                clipped(ui, &format!("{}  ->  {}", r.old.name, r.new.name), p.muted);
            });
            actions(ui, app, p);
        });
    } else {
        ui.label(
            RichText::new("Analysis Results")
                .size(30.)
                .strong()
                .color(p.text),
        );
        clipped(ui, &format!("{}  ->  {}", r.old.name, r.new.name), p.muted);
        actions(ui, app, p);
    }
    ui.add_space(16.);
    summary(ui, p, &r.summary);
    if !r.warnings.is_empty() {
        egui::CollapsingHeader::new(format!("Parser warnings ({})", r.warnings.len())).show(
            ui,
            |ui| {
                egui::ScrollArea::vertical().max_height(90.).show(ui, |ui| {
                    for w in &r.warnings {
                        ui.label(RichText::new(w).color(p.amber));
                    }
                });
            },
        );
    }
    ui.add_space(16.);
    tab_bar(ui, app, p);
    ui.add_space(12.);
    match app.tab {
        ResultTab::Exports => export_toolbar(ui, app, p),
        ResultTab::Imports => search_box(
            ui,
            &mut app.import_search,
            "Search library or function...",
            p,
        ),
    }
    ui.add_space(12.);
    match app.tab {
        ResultTab::Exports => {
            filter_exports(app, &r);
            if app.selected.is_some_and(|i| !app.filtered.contains(&i)) {
                app.selected = None;
            }
        }
        ResultTab::Imports => {
            filter_imports(app, &r);
            if app
                .import_selected
                .is_some_and(|i| !app.import_filtered.contains(&i))
            {
                app.import_selected = None;
            }
        }
    }
    let split = ui.available_width() >= l::SPLIT_BREAKPOINT;
    let selected = match app.tab {
        ResultTab::Exports => app.selected.is_some(),
        ResultTab::Imports => app.import_selected.is_some(),
    };
    let remaining = body_budget.unwrap_or_else(|| ui.available_height().max(80.));
    if split {
        let table_w = ui.available_width() - l::DETAILS_WIDTH - l::PANEL_GAP;
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = l::PANEL_GAP;
            ui.allocate_ui_with_layout(
                Vec2::new(table_w, remaining),
                Layout::top_down(Align::LEFT),
                |ui| {
                    ui.set_width(table_w);
                    table(ui, app, p, &r, remaining - l::TABLE_HEADER_HEIGHT);
                },
            );
            ui.allocate_ui_with_layout(
                Vec2::new(l::DETAILS_WIDTH, remaining),
                Layout::top_down(Align::LEFT),
                |ui| {
                    ui.set_width(l::DETAILS_WIDTH);
                    details(ui, app, p, &r, remaining);
                },
            );
        });
    } else {
        let detail_height = if selected {
            (remaining * 0.48)
                .clamp(150., 210.)
                .min((remaining - 80.).max(28.))
        } else {
            0.
        };
        table(
            ui,
            app,
            p,
            &r,
            (remaining - detail_height - if selected { 8. } else { 0. } - l::TABLE_HEADER_HEIGHT)
                .max(1.),
        );
        if selected {
            ui.add_space(8.);
            details(ui, app, p, &r, detail_height);
        }
    }
}
fn search_box(ui: &mut Ui, value: &mut String, hint: &str, p: Palette) {
    let width = ui.available_width().min(310.);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.;
        let clear = !value.is_empty();
        let edit_width = if clear {
            (width - 40.).max(100.)
        } else {
            width
        };
        ui.add_sized(
            [edit_width, l::BUTTON_HEIGHT],
            egui::TextEdit::singleline(value)
                .hint_text(hint)
                .desired_width(edit_width),
        );
        if clear
            && ui
                .add_sized(
                    [36., l::BUTTON_HEIGHT],
                    egui::Button::new(RichText::new("X").color(p.muted)),
                )
                .on_hover_text("Clear search")
                .clicked()
        {
            value.clear();
        }
    });
}
fn export_toolbar(ui: &mut Ui, app: &mut App, p: Palette) {
    let wide = ui.available_width() >= 720.;
    let filters = |ui: &mut Ui, app: &mut App| {
        ui.spacing_mut().interact_size.y = l::BUTTON_HEIGHT;
        egui::ComboBox::from_id_salt("export-status")
            .width(110.)
            .selected_text(format!("Status: {}", app.status_filter))
            .show_ui(ui, |ui| {
                for s in ["All", "Added", "Removed", "Changed", "Unchanged"] {
                    ui.selectable_value(&mut app.status_filter, s.into(), s);
                }
            });
        egui::ComboBox::from_id_salt("export-risk")
            .width(100.)
            .selected_text(format!("Risk: {}", app.risk_filter))
            .show_ui(ui, |ui| {
                for s in ["All", "High", "Medium", "Low"] {
                    ui.selectable_value(&mut app.risk_filter, s.into(), s);
                }
            });
        egui::ComboBox::from_id_salt("export-sort")
            .width(135.)
            .selected_text(format!("Sort: {}", app.sort))
            .show_ui(ui, |ui| {
                for s in ["Name", "Status", "Ordinal"] {
                    ui.selectable_value(&mut app.sort, s.into(), s);
                }
            });
    };
    if wide {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.;
            search_box(ui, &mut app.search, "Search exports...", p);
            filters(ui, app);
        });
    } else {
        search_box(ui, &mut app.search, "Search exports...", p);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 8.;
            filters(ui, app);
        });
    }
}
fn filter_exports(app: &mut App, r: &Report) {
    let key = (
        app.search.clone(),
        app.status_filter.clone(),
        app.risk_filter.clone(),
        app.sort.clone(),
    );
    if app.filter_key.as_ref() == Some(&key) {
        return;
    }
    let q = app.search.to_lowercase();
    app.filtered = r
        .exports
        .iter()
        .enumerate()
        .filter(|(_, e)| {
            e.key.to_lowercase().contains(&q)
                && (app.status_filter == "All" || format!("{:?}", e.status) == app.status_filter)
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
fn filter_imports(app: &mut App, r: &Report) {
    if app.import_filter_key.as_ref() == Some(&app.import_search) {
        return;
    }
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
fn cell(ui: &mut Ui, text: &str, color: egui::Color32) {
    ui.add_space(8.);
    clipped(ui, text, color);
}
fn status_badge(ui: &mut Ui, p: Palette, s: Status) {
    ui.add_space(8.);
    let text = format!("{s:?}");
    let color = status_color(p, s);
    let font = egui::FontId::proportional(12.);
    let galley = ui.painter().layout_no_wrap(text, font, color);
    let (rect, _) =
        ui.allocate_exact_size(Vec2::new(galley.size().x + 16., 22.), egui::Sense::hover());
    ui.painter()
        .rect_filled(rect, 6, color.gamma_multiply(0.13));
    ui.painter()
        .galley(rect.center() - galley.size() * 0.5, galley, color);
}
fn table(ui: &mut Ui, app: &mut App, p: Palette, r: &Report, body_height: f32) {
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(10., 0.);
        table_inner(ui, app, p, r, body_height);
    });
}
fn table_inner(ui: &mut Ui, app: &mut App, p: Palette, r: &Report, body_height: f32) {
    let export = app.tab == ResultTab::Exports;
    let width = (ui.available_width() - ui.spacing().scroll.allocated_width()).max(0.);
    let last = if export { 100. } else { 90. };
    let usable = (width - 110. - last - 30.).max(80.);
    let second = if export {
        (usable - 85.).max(40.)
    } else {
        usable * 0.43
    };
    let third = if export {
        85.
    } else {
        (usable - second).max(40.)
    };
    let labels = if export {
        ["Status", "Export", "Ordinal", "Risk"]
    } else {
        ["Status", "Library", "Symbol", "Type"]
    };
    TableBuilder::new(ui)
        .id_salt(if export {
            "export-table"
        } else {
            "import-table"
        })
        .auto_shrink([false, true])
        .striped(true)
        .sense(egui::Sense::click())
        .cell_layout(Layout::left_to_right(Align::Center))
        .column(Column::exact(110.).clip(true))
        .column(Column::exact(second).clip(true))
        .column(Column::exact(third).clip(true))
        .column(Column::exact(last).clip(true))
        .min_scrolled_height(0.)
        .max_scroll_height(body_height.max(1.))
        .header(l::TABLE_HEADER_HEIGHT, |mut h| {
            for (n, label) in labels.iter().enumerate() {
                h.col(|ui| {
                    if export && n == 2 {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.add_space(8.);
                            ui.strong(*label);
                        });
                    } else {
                        ui.add_space(8.);
                        ui.strong(*label);
                    }
                });
            }
        })
        .body(|body| {
            let len = if export {
                app.filtered.len()
            } else {
                app.import_filtered.len()
            };
            body.rows(l::TABLE_ROW_HEIGHT, len, |mut row| {
                let index = if export {
                    app.filtered[row.index()]
                } else {
                    app.import_filtered[row.index()]
                };
                row.set_selected(if export {
                    app.selected == Some(index)
                } else {
                    app.import_selected == Some(index)
                });
                if export {
                    let e = &r.exports[index];
                    row.col(|ui| status_badge(ui, p, e.status));
                    row.col(|ui| cell(ui, &e.key, p.text));
                    row.col(|ui| {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.add_space(8.);
                            if let Some(e) = e.new.as_ref().or(e.old.as_ref()) {
                                ui.label(e.ordinal.to_string());
                            }
                        });
                    });
                    row.col(|ui| {
                        ui.add_space(8.);
                        if let Some(risk) = app.risk_by_key.get(&e.key) {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.;
                                let (rect, _) =
                                    ui.allocate_exact_size(Vec2::splat(8.), egui::Sense::hover());
                                ui.painter()
                                    .circle_filled(rect.center(), 4., risk_color(p, *risk));
                                ui.label(
                                    RichText::new(format!("{risk:?}")).color(risk_color(p, *risk)),
                                );
                            });
                        } else {
                            ui.label(RichText::new("-").color(p.muted));
                        }
                    });
                    if row.response().clicked() {
                        app.selected = Some(index);
                    }
                } else {
                    let i = &r.imports[index];
                    row.col(|ui| status_badge(ui, p, i.status));
                    row.col(|ui| cell(ui, &i.import.library, p.text));
                    row.col(|ui| cell(ui, &symbol(&i.import.symbol), p.text));
                    row.col(|ui| {
                        cell(ui, if i.import.delay { "Delay" } else { "Normal" }, p.muted)
                    });
                    if row.response().clicked() {
                        app.import_selected = Some(index);
                    }
                }
            });
        });
}
fn value_section(ui: &mut Ui, p: Palette, label: &str, value: Option<&Export>) {
    ui.label(RichText::new(label).size(12.).strong().color(p.muted));
    if let Some(e) = value {
        ui.label(format!("Ordinal: {}\nRVA: 0x{:X}", e.ordinal, e.rva));
        if let Some(f) = &e.forwarder {
            ui.label(format!("Forwarder: {f}"));
        }
        if !e.names.is_empty() {
            ui.label(format!(
                "Names: {}",
                e.names.iter().cloned().collect::<Vec<_>>().join(", ")
            ));
        }
    } else {
        ui.label(RichText::new("Absent").color(p.muted));
    }
}
fn details(ui: &mut Ui, app: &App, p: Palette, r: &Report, height: f32) {
    c::card(ui, p, |ui| {
        ui.set_width(ui.available_width());
        egui::ScrollArea::vertical()
            .max_height((height - 34.).max(28.))
            .auto_shrink([false, true])
            .show(ui, |ui| {
                ui.label(
                    RichText::new(if app.tab == ResultTab::Exports {
                        "Export Details"
                    } else {
                        "Import Details"
                    })
                    .size(18.)
                    .strong(),
                );
                ui.add_space(8.);
                match app.tab {
                    ResultTab::Exports => {
                        if let Some(e) = app.selected.and_then(|i| r.exports.get(i)) {
                            ui.label(RichText::new(&e.key).strong());
                            c::pill(ui, &format!("{:?}", e.status), status_color(p, e.status));
                            ui.separator();
                            value_section(ui, p, "Old", e.old.as_ref());
                            ui.add_space(8.);
                            value_section(ui, p, "New", e.new.as_ref());
                            for risk in r.risks.iter().filter(|risk| risk.subject == e.key) {
                                ui.separator();
                                ui.label(
                                    RichText::new(format!("{:?} risk", risk.level))
                                        .strong()
                                        .color(risk_color(p, risk.level)),
                                );
                                ui.label(&risk.explanation);
                                ui.label(RichText::new(&risk.rationale).color(p.muted));
                            }
                        } else {
                            ui.label(
                                RichText::new(
                                    "Select an export to inspect its values and risk information.",
                                )
                                .color(p.muted),
                            );
                        }
                    }
                    ResultTab::Imports => {
                        if let Some(i) = app.import_selected.and_then(|i| r.imports.get(i)) {
                            let name =
                                format!("{} / {}", i.import.library, symbol(&i.import.symbol));
                            ui.label(RichText::new(&name).strong());
                            c::pill(ui, &format!("{:?}", i.status), status_color(p, i.status));
                            ui.separator();
                            ui.label(format!(
                                "Type: {}",
                                if i.import.delay { "Delay" } else { "Normal" }
                            ));
                            ui.label(format!(
                                "Old: {}",
                                if i.status == Status::Added {
                                    "Absent"
                                } else {
                                    &name
                                }
                            ));
                            ui.label(format!(
                                "New: {}",
                                if i.status == Status::Removed {
                                    "Absent"
                                } else {
                                    &name
                                }
                            ));
                            for risk in r
                                .risks
                                .iter()
                                .filter(|risk| risk.subject == i.import.library)
                            {
                                ui.separator();
                                ui.label(
                                    RichText::new(format!("{:?} risk", risk.level))
                                        .color(risk_color(p, risk.level)),
                                );
                                ui.label(&risk.explanation);
                                ui.label(RichText::new(&risk.rationale).color(p.muted));
                            }
                        } else {
                            ui.label(
                                RichText::new(
                                    "Select an import to inspect its values and risk information.",
                                )
                                .color(p.muted),
                            );
                        }
                    }
                }
            });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use dlldiff::{
        core::{comparator, pe_parser},
        storage::State,
    };
    use std::{
        path::Path,
        sync::{Arc, atomic::AtomicBool},
    };

    fn fixture() -> (App, Arc<Report>) {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let cancel = AtomicBool::new(false);
        let old = pe_parser::analyze(&root.join("examples/fixtures/old.dll"), &cancel).unwrap();
        let new = pe_parser::analyze(&root.join("examples/fixtures/new.dll"), &cancel).unwrap();
        let report = Arc::new(comparator::compare(&old, &new));
        let app = App::with_state(&egui::Context::default(), State::default());
        (app, report)
    }

    #[test]
    fn filtering_clears_hidden_selections() {
        let (mut app, report) = fixture();
        let ctx = egui::Context::default();
        app.show_report(report.clone());
        app.selected = Some(0);
        app.search = "no-match-for-this-export".into();
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let p = Palette::for_theme(app.state.theme);
                show(ui, &mut app, p);
            });
        });
        assert!(app.filtered.is_empty());
        assert!(app.selected.is_none());
        app.tab = ResultTab::Imports;
        app.import_selected = Some(0);
        app.import_search = "no-match-for-this-import".into();
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let p = Palette::for_theme(app.state.theme);
                show(ui, &mut app, p);
            });
        });
        assert!(app.import_filtered.is_empty());
        assert!(app.import_selected.is_none());
    }

    #[test]
    fn entire_export_row_is_selectable() {
        let (mut app, report) = fixture();
        filter_exports(&mut app, &report);
        let ctx = egui::Context::default();
        let pos = egui::pos2(600., 64.);
        for events in [
            vec![egui::Event::PointerMoved(pos)],
            vec![egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            }],
            vec![egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            }],
        ] {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    Vec2::new(760., 520.),
                )),
                events,
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let p = Palette::for_theme(app.state.theme);
                    table(ui, &mut app, p, &report, 300.);
                });
            });
        }
        assert_eq!(app.selected, app.filtered.first().copied());
        assert!(app.selected.is_some());
    }
    #[test]
    fn tabs_can_be_activated_with_the_keyboard() {
        let (mut app, _) = fixture();
        let ctx = egui::Context::default();
        let p = Palette::for_theme(app.state.theme);
        let key = |key, pressed| egui::Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        for events in [
            vec![],
            vec![key(egui::Key::Tab, true)],
            vec![key(egui::Key::Tab, false)],
            vec![key(egui::Key::Tab, true)],
            vec![key(egui::Key::Tab, false)],
            vec![key(egui::Key::Enter, true)],
        ] {
            let _ = ctx.run(
                egui::RawInput {
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| tab_bar(ui, &mut app, p));
                },
            );
        }
        assert_eq!(app.tab, ResultTab::Imports);
    }
}
