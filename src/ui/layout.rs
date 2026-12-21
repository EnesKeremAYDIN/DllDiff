use egui::{Align, Layout, Ui, Vec2};

pub const SIDEBAR_WIDTH: f32 = 200.0;
pub const SIDEBAR_COMPACT_WIDTH: f32 = 72.0;
pub const CONTENT_PADDING: f32 = 24.0;
pub const PANEL_GAP: f32 = 16.0;
pub const CARD_PADDING: i8 = 16;
pub const BUTTON_HEIGHT: f32 = 36.0;
pub const TABLE_ROW_HEIGHT: f32 = 36.0;
pub const TABLE_HEADER_HEIGHT: f32 = 38.0;
pub const DETAILS_WIDTH: f32 = 340.0;
pub const SPLIT_BREAKPOINT: f32 = 1100.0;
pub const SUMMARY_BREAKPOINT: f32 = 1100.0;

pub fn sidebar_width(window_width: f32) -> f32 {
    if window_width < 900.0 {
        SIDEBAR_COMPACT_WIDTH
    } else if window_width < 1100.0 {
        168.0
    } else {
        SIDEBAR_WIDTH
    }
}

pub fn content_padding(window_width: f32) -> i8 {
    if window_width < 900.0 {
        16
    } else {
        CONTENT_PADDING as i8
    }
}

pub fn two_columns(ui: &mut Ui, gap: f32, mut add: impl FnMut(&mut Ui, usize)) {
    let width = ((ui.available_width() - gap) / 2.0).max(0.0);
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        for index in 0..2 {
            ui.allocate_ui_with_layout(
                Vec2::new(width, 0.0),
                Layout::top_down(Align::LEFT),
                |ui| {
                    ui.set_width(width);
                    add(ui, index);
                },
            );
        }
    });
}

pub fn bounded(ui: &mut Ui, max_width: f32, add: impl FnOnce(&mut Ui)) {
    let width = ui.available_width().min(max_width);
    ui.allocate_ui_with_layout(Vec2::new(width, 0.0), Layout::top_down(Align::LEFT), |ui| {
        ui.set_width(width);
        add(ui);
    });
}
