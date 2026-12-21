use crate::{
    app::{App, Page, ResultTab},
    ui::{layout as l, results, theme::Palette, views},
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
        for size in [
            Vec2::new(760., 520.),
            Vec2::new(1024., 768.),
            Vec2::new(1180., 780.),
            Vec2::new(1920., 1080.),
            Vec2::new(2560., 1440.),
        ] {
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
                            .exact_width(l::sidebar_width(size.x))
                            .show(ctx, |_| {});
                        egui::CentralPanel::default()
                            .frame(
                                egui::Frame::new()
                                    .inner_margin(egui::Margin::same(l::content_padding(size.x))),
                            )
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
                                    Page::Results => results::show(ui, &mut app, palette),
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

#[test]
fn results_resize_with_long_names_and_virtualized_rows_at_dpi_scales() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let cancel = AtomicBool::new(false);
    let old = pe_parser::analyze(&root.join("examples/fixtures/old.dll"), &cancel).unwrap();
    let new = pe_parser::analyze(&root.join("examples/fixtures/new.dll"), &cancel).unwrap();
    let mut report = comparator::compare(&old, &new);
    report.old.name = "long_filename_".repeat(35);
    let template = report.exports[0].clone();
    report.exports = (0..5000)
        .map(|n| {
            let mut e = template.clone();
            e.key = format!("{}_{n:05}", "VeryLongExportName".repeat(12));
            e
        })
        .collect();
    let report = Arc::new(report);
    for theme in [Theme::Dark, Theme::Light] {
        let ctx = Context::default();
        let mut app = App::with_state(
            &ctx,
            State {
                theme,
                ..Default::default()
            },
        );
        app.show_report(report.clone());
        app.selected = Some(0);
        for scale in [1.0, 1.25, 1.5] {
            for size in [
                Vec2::new(760., 520.),
                Vec2::new(1024., 768.),
                Vec2::new(1180., 780.),
                Vec2::new(1920., 1080.),
                Vec2::new(2560., 1440.),
            ] {
                let mut input = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                    ..Default::default()
                };
                input
                    .viewports
                    .get_mut(&egui::ViewportId::ROOT)
                    .unwrap()
                    .native_pixels_per_point = Some(scale);
                let _ = ctx.run(input, |ctx| {
                    egui::SidePanel::left("navigation")
                        .exact_width(l::sidebar_width(size.x))
                        .show(ctx, |_| {});
                    egui::CentralPanel::default()
                        .frame(
                            egui::Frame::new()
                                .inner_margin(egui::Margin::same(l::content_padding(size.x))),
                        )
                        .show(ctx, |ui| {
                            let right = ui.max_rect().right();
                            let p = Palette::for_theme(theme);
                            results::show(ui, &mut app, p);
                            assert!(
                                ui.min_rect().right() <= right + 2.,
                                "overflow at {size:?}, {scale}: {:?}, right {right}",
                                ui.min_rect()
                            );
                        });
                });
                assert!((ctx.pixels_per_point() - scale).abs() < 0.01);
                assert_eq!(app.filtered.len(), 5000);
                assert_eq!(app.selected, Some(0));
            }
        }
    }
}
