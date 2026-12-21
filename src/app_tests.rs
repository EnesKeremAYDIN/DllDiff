use crate::{
    app::{App, Page, ResultTab},
    ui::{theme::Palette, views},
};
use dlldiff::{
    core::{comparator, pe_parser},
    storage::{State, Theme},
};
use egui::{Context, Pos2, Rect, Vec2};
use std::{
    path::Path,
    sync::{Arc, atomic::AtomicBool},
};

#[test]
fn workspace_views_fit_supported_sizes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let cancel = AtomicBool::new(false);
    let old = pe_parser::analyze(&root.join("examples/fixtures/old.dll"), &cancel).unwrap();
    let new = pe_parser::analyze(&root.join("examples/fixtures/new.dll"), &cancel).unwrap();
    let report = Arc::new(comparator::compare(&old, &new));
    for theme in [Theme::Dark, Theme::Light] {
        for size in [Vec2::new(760., 520.), Vec2::new(1180., 780.)] {
            for page in [
                Page::Dashboard,
                Page::Compare,
                Page::Results,
                Page::History,
                Page::Settings,
                Page::About,
            ] {
                let ctx = Context::default();
                let state = State {
                    theme,
                    ..Default::default()
                };
                let mut app = App::with_state(&ctx, state);
                app.show_report(report.clone());
                app.page = page;
                let palette = Palette::for_theme(theme);
                for tab in [ResultTab::Exports, ResultTab::Imports] {
                    app.tab = tab;
                    let input = egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                        ..Default::default()
                    };
                    let _ = ctx.run(input, |ctx| {
                        egui::SidePanel::left("sidebar")
                            .exact_width(if size.x < 900. { 154. } else { 200. })
                            .show(ctx, |_| {});
                        egui::CentralPanel::default()
                            .frame(egui::Frame::new().inner_margin(egui::Margin::same(24)))
                            .show(ctx, |ui| {
                                match page {
                                    Page::Dashboard => {
                                        egui::ScrollArea::vertical()
                                            .show(ui, |ui| views::dashboard(ui, &mut app, palette));
                                    }
                                    Page::Compare => {
                                        egui::ScrollArea::vertical().show(ui, |ui| {
                                            views::compare(ui, &mut app, palette, ctx)
                                        });
                                    }
                                    Page::Results => views::results(ui, &mut app, palette),
                                    Page::History => views::history(ui, &mut app, palette, ctx),
                                    Page::Settings => views::settings(ui, &mut app, palette, ctx),
                                    Page::About => views::about(ui, palette),
                                }
                                assert!(
                                    ui.min_rect().right() <= ui.max_rect().right() + 2.,
                                    "{page:?} {size:?} exceeded the content width: {:?} vs {:?}",
                                    ui.min_rect(),
                                    ui.max_rect()
                                );
                            });
                    });
                }
            }
        }
    }
}
