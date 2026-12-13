//! Values transcribed from 02_Design_System.png and 03_Ribbon.png (logical pixels).
use egui::{Color32, Ui};
pub const PRIMARY: Color32 = Color32::from_rgb(0x00, 0x8b, 0x3e);
pub const ACCENT: Color32 = Color32::from_rgb(0xf1, 0x7f, 0x50);
pub const BACKGROUND: Color32 = Color32::WHITE;
pub const SURFACE: Color32 = Color32::from_rgb(0xf7, 0xf8, 0xfa);
pub const SOFT_GREEN: Color32 = Color32::from_rgb(0xe8, 0xf5, 0xed);
pub const SOFT_ORANGE: Color32 = Color32::from_rgb(0xff, 0xf1, 0xe9);
pub const TEXT: Color32 = Color32::from_rgb(0x18, 0x2b, 0x24);
pub const MUTED: Color32 = Color32::from_rgb(0x66, 0x70, 0x85);
pub const BORDER: Color32 = Color32::from_rgb(0xe5, 0xe7, 0xeb);
pub const SUCCESS: Color32 = Color32::from_rgb(0x22, 0xc5, 0x5e);
pub const WARNING: Color32 = Color32::from_rgb(0xd9, 0x77, 0x06);
pub const ERROR: Color32 = Color32::from_rgb(0xdc, 0x26, 0x26);
pub const PANEL_TITLE: f32 = 22.0;
pub const LESSON_TITLE: f32 = 20.0;
pub const GROUP_TITLE: f32 = 16.0;
pub const BODY: f32 = 14.0;
pub const SUPPORTING: f32 = 13.0;
pub const ICON: f32 = 24.0;
pub const RADIUS: u8 = 8;
pub const SPACE: f32 = 8.0;
pub const GAP: f32 = 12.0;
pub const PADDING: i8 = 16;
pub const ACTION_HEIGHT: f32 = 40.0;

/// Apply only inside a child UI. Never mutate the Context or WordCraft theme.
pub fn scope<R>(ui: &mut Ui, render: impl FnOnce(&mut Ui) -> R) -> egui::InnerResponse<R> {
    ui.scope(|ui| {
        let style = ui.style_mut();
        style.override_font_id = Some(egui::FontId::proportional(BODY));
        style.visuals.override_text_color = Some(TEXT);
        style.visuals.dark_mode = false;
        style.visuals.panel_fill = BACKGROUND;
        style.visuals.window_fill = BACKGROUND;
        style.visuals.extreme_bg_color = BORDER;
        style.visuals.faint_bg_color = SURFACE;
        style.spacing.item_spacing = egui::vec2(GAP, SPACE);
        style.spacing.button_padding = egui::vec2(GAP, SPACE);
        style.visuals.selection.stroke.color = PRIMARY;
        style.visuals.widgets.noninteractive.fg_stroke.color = TEXT;
        style.visuals.widgets.inactive.fg_stroke.color = TEXT;
        style.visuals.widgets.hovered.fg_stroke.color = TEXT;
        style.visuals.widgets.active.fg_stroke.color = TEXT;
        style.visuals.widgets.open.fg_stroke.color = TEXT;
        style.visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, BORDER);
        style.visuals.widgets.inactive.weak_bg_fill = BACKGROUND;
        style.visuals.widgets.hovered.weak_bg_fill = SOFT_GREEN;
        style.visuals.widgets.active.weak_bg_fill = SOFT_GREEN;
        for widget in [
            &mut style.visuals.widgets.inactive,
            &mut style.visuals.widgets.hovered,
            &mut style.visuals.widgets.active,
            &mut style.visuals.widgets.noninteractive,
        ] {
            widget.corner_radius = egui::CornerRadius::same(RADIUS);
        }
        style.visuals.widgets.inactive.bg_fill = BACKGROUND;
        style.visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, BORDER);
        style.visuals.widgets.hovered.bg_fill = SOFT_GREEN;
        style.visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, PRIMARY);
        style.visuals.widgets.active.bg_fill = SOFT_GREEN;
        style.visuals.widgets.active.bg_stroke = egui::Stroke::new(2.0, PRIMARY);
        render(ui)
    })
}
