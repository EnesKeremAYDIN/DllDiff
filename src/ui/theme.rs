use dlldiff::storage::Theme;
use egui::{Color32, CornerRadius, Stroke, Style, Visuals};

#[derive(Clone, Copy)]
pub struct Palette {
    pub bg: Color32,
    pub sidebar: Color32,
    pub panel: Color32,
    pub raised: Color32,
    pub line: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub accent: Color32,
    pub accent_bg: Color32,
    pub green: Color32,
    pub red: Color32,
    pub amber: Color32,
}
fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}
impl Palette {
    pub fn for_theme(t: Theme) -> Self {
        match t {
            Theme::Dark => Self {
                bg: rgb(16, 21, 30),
                sidebar: rgb(20, 27, 38),
                panel: rgb(24, 32, 44),
                raised: rgb(31, 41, 56),
                line: rgb(45, 58, 76),
                text: rgb(232, 239, 249),
                muted: rgb(151, 168, 190),
                accent: rgb(104, 174, 255),
                accent_bg: rgb(34, 62, 96),
                green: rgb(81, 204, 157),
                red: rgb(255, 113, 125),
                amber: rgb(245, 182, 91),
            },
            Theme::Light => Self {
                bg: rgb(242, 245, 250),
                sidebar: rgb(232, 238, 247),
                panel: rgb(255, 255, 255),
                raised: rgb(235, 240, 248),
                line: rgb(204, 215, 230),
                text: rgb(28, 41, 59),
                muted: rgb(80, 99, 124),
                accent: rgb(24, 98, 190),
                accent_bg: rgb(212, 229, 251),
                green: rgb(15, 128, 84),
                red: rgb(190, 49, 70),
                amber: rgb(153, 88, 12),
            },
        }
    }
    pub fn apply(self, ctx: &egui::Context, theme: Theme) {
        let mut v = match theme {
            Theme::Dark => Visuals::dark(),
            Theme::Light => Visuals::light(),
        };
        v.panel_fill = self.bg;
        v.window_fill = self.panel;
        v.extreme_bg_color = self.bg;
        v.faint_bg_color = self.raised;
        v.override_text_color = Some(self.text);
        v.selection.bg_fill = self.accent_bg;
        v.selection.stroke = Stroke::new(1.0_f32, self.accent);
        v.widgets.noninteractive.bg_fill = self.panel;
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, self.line);
        v.widgets.inactive.bg_fill = self.raised;
        v.widgets.inactive.weak_bg_fill = self.raised;
        v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, self.line);
        v.widgets.hovered.bg_fill = self.accent_bg;
        v.widgets.hovered.weak_bg_fill = self.accent_bg;
        v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, self.accent);
        v.widgets.active.bg_fill = self.accent_bg;
        v.widgets.active.weak_bg_fill = self.accent_bg;
        v.widgets.active.bg_stroke = Stroke::new(1.0_f32, self.accent);
        v.widgets.inactive.corner_radius = CornerRadius::same(7);
        let mut style = Style {
            visuals: v,
            ..Default::default()
        };
        style
            .text_styles
            .insert(egui::TextStyle::Small, egui::FontId::proportional(12.0));
        style
            .text_styles
            .insert(egui::TextStyle::Body, egui::FontId::proportional(14.0));
        style
            .text_styles
            .insert(egui::TextStyle::Button, egui::FontId::proportional(14.0));
        style.spacing.item_spacing = egui::vec2(10.0, 9.0);
        style.spacing.button_padding = egui::vec2(12.0, 8.0);
        ctx.set_style(style);
    }
}
