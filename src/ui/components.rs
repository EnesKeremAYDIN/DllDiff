use super::{layout as l, theme::Palette};
use egui::{Color32, CornerRadius, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Ui, Vec2};

pub fn heading(ui: &mut Ui, p: Palette, eyebrow: &str, title: &str, subtitle: &str) {
    ui.label(
        RichText::new(eyebrow.to_uppercase())
            .size(11.0)
            .strong()
            .color(p.accent),
    );
    ui.label(RichText::new(title).size(30.0).strong().color(p.text));
    ui.label(RichText::new(subtitle).size(14.0).color(p.muted));
    ui.add_space(12.0);
}
pub fn card<R>(ui: &mut Ui, p: Palette, f: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::new()
        .fill(p.panel)
        .stroke(Stroke::new(1.0_f32, p.line))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(egui::Margin::same(l::CARD_PADDING))
        .show(ui, f)
        .inner
}
pub fn pill(ui: &mut Ui, text: &str, color: Color32) {
    egui::Frame::new()
        .fill(color.gamma_multiply(0.13))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(egui::Margin::symmetric(8, 4))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(12.0).strong().color(color));
        });
}
pub fn primary(ui: &mut Ui, p: Palette, label: &str, enabled: bool) -> bool {
    primary_sized(ui, p, label, enabled, Vec2::new(0., l::BUTTON_HEIGHT))
}
pub fn primary_sized(ui: &mut Ui, p: Palette, label: &str, enabled: bool, size: Vec2) -> bool {
    ui.add_enabled(
        enabled,
        egui::Button::new(RichText::new(label).strong().color(if enabled {
            if p.accent.r() < 60 {
                Color32::WHITE
            } else {
                Color32::from_rgb(14, 29, 47)
            }
        } else {
            p.muted
        }))
        .fill(if enabled { p.accent } else { p.raised })
        .corner_radius(8)
        .min_size(size),
    )
    .clicked()
}
pub fn mark(ui: &mut Ui, p: Palette, size: f32) {
    let (r, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(r, CornerRadius::same(10), p.accent_bg);
    let point = |x: f32, y: f32| Pos2::new(r.left() + x * size, r.top() + y * size);
    let stroke = Stroke::new(size * 0.065, p.accent);
    painter.line_segment([point(0.25, 0.24), point(0.25, 0.76)], stroke);
    painter.line_segment([point(0.25, 0.24), point(0.57, 0.24)], stroke);
    painter.line_segment([point(0.57, 0.24), point(0.75, 0.42)], stroke);
    painter.line_segment([point(0.75, 0.42), point(0.75, 0.59)], stroke);
    painter.line_segment([point(0.75, 0.59), point(0.57, 0.76)], stroke);
    painter.line_segment([point(0.57, 0.76), point(0.25, 0.76)], stroke);
    painter.line_segment(
        [point(0.42, 0.39), point(0.42, 0.62)],
        Stroke::new(size * 0.055, p.green),
    );
}
pub fn nav_row(
    ui: &mut Ui,
    p: Palette,
    index: usize,
    label: &str,
    active: bool,
    compact: bool,
) -> bool {
    let (r, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 40.), Sense::click());
    let painter = ui.painter();
    if active {
        painter.rect_filled(r, CornerRadius::same(8), p.accent_bg);
        painter.rect_filled(
            Rect::from_min_size(r.left_top() + Vec2::new(0., 9.), Vec2::new(3., 20.)),
            CornerRadius::same(2),
            p.accent,
        );
    } else if response.hovered() {
        painter.rect_filled(r, CornerRadius::same(8), p.raised);
    }
    if response.has_focus() {
        painter.rect_stroke(r, 8, Stroke::new(1.0_f32, p.accent), StrokeKind::Inside);
    }
    let c = if active { p.accent } else { p.muted };
    let origin =
        r.left_center() + Vec2::new(if compact { (r.width() - 20.) / 2. } else { 10. }, -10.);
    let pt = |x: f32, y: f32| origin + Vec2::new(x, y);
    let s = Stroke::new(1.6_f32, c);
    match index {
        0 => {
            for (x, y) in [(3., 3.), (11., 3.), (3., 11.), (11., 11.)] {
                painter.rect_stroke(
                    Rect::from_min_size(pt(x, y), Vec2::splat(6.)),
                    CornerRadius::same(1),
                    s,
                    StrokeKind::Inside,
                );
            }
        }
        1 => {
            painter.line_segment([pt(3., 6.), pt(17., 6.)], s);
            painter.line_segment([pt(13., 2.), pt(17., 6.)], s);
            painter.line_segment([pt(17., 14.), pt(3., 14.)], s);
            painter.line_segment([pt(7., 10.), pt(3., 14.)], s);
        }
        2 => {
            painter.circle_stroke(pt(10., 10.), 7., s);
            painter.line_segment([pt(10., 5.), pt(10., 10.)], s);
            painter.line_segment([pt(10., 10.), pt(14., 12.)], s);
        }
        3 => {
            painter.circle_stroke(pt(10., 10.), 6., s);
            painter.circle_stroke(pt(10., 10.), 2., s);
            for (a, b) in [
                ((10., 1.), (10., 4.)),
                ((10., 16.), (10., 19.)),
                ((1., 10.), (4., 10.)),
                ((16., 10.), (19., 10.)),
            ] {
                painter.line_segment([pt(a.0, a.1), pt(b.0, b.1)], s);
            }
        }
        _ => {
            painter.circle_stroke(pt(10., 10.), 7., s);
            painter.circle_filled(pt(10., 6.), 1., c);
            painter.line_segment([pt(10., 9.), pt(10., 14.)], s);
        }
    }
    if !compact {
        painter.text(
            r.left_center() + Vec2::new(40., 0.),
            egui::Align2::LEFT_CENTER,
            label,
            egui::FontId::proportional(14.),
            if active { p.accent } else { p.text },
        );
    }
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    let response = if compact {
        response.on_hover_text(label)
    } else {
        response
    };
    response.clicked()
}
pub fn diagram(ui: &mut Ui, p: Palette) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(190., 112.), Sense::hover());
    let painter = ui.painter();
    for (x, label, color) in [(8., "OLD", p.muted), (105., "NEW", p.accent)] {
        let boxr = Rect::from_min_size(r.left_top() + Vec2::new(x, 9.), Vec2::new(76., 91.));
        painter.rect_filled(boxr, CornerRadius::same(8), p.raised);
        painter.rect_stroke(
            boxr,
            CornerRadius::same(8),
            Stroke::new(1.0_f32, p.line),
            StrokeKind::Inside,
        );
        painter.text(
            boxr.left_top() + Vec2::new(9., 9.),
            egui::Align2::LEFT_TOP,
            label,
            egui::FontId::monospace(11.),
            color,
        );
        for n in 0..3 {
            let a = boxr.left_top() + Vec2::new(10., 34. + n as f32 * 14.);
            painter.line_segment(
                [a, a + Vec2::new(48. - n as f32 * 8., 0.)],
                Stroke::new(2_f32, color.gamma_multiply(0.7)),
            );
        }
    }
    painter.line_segment(
        [
            r.left_top() + Vec2::new(84., 54.),
            r.left_top() + Vec2::new(105., 54.),
        ],
        Stroke::new(2_f32, p.green),
    );
}
