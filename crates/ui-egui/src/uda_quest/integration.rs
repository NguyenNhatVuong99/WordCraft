//! Ribbon and empty panel only. No lesson operations, grading or progress storage.
use craft::menu::ribbon::{RibbonGroup, RibbonRow};
use egui::{Align, Layout, RichText, Ui, vec2};

use super::{
    components,
    icons::{self, Icon},
    tokens as t,
};

pub(crate) const TAB: &str = "UDA Quest";

/// Read-only presentation supplied by the progress application when it is connected.
pub(crate) struct ProgressView {
    pub level: u32,
    pub xp: u32,
    pub target: Option<u32>,
}

#[derive(Default)]
pub(crate) struct QuestUi {
    pub visible: bool,
    pub collapsed: bool,
    pub progress: Option<ProgressView>,
    logo: Option<egui::TextureHandle>,
    logo_error: Option<String>,
}

pub(crate) fn ribbon(row: &mut RibbonRow<'_>, state: &mut QuestUi) {
    row.group(RibbonGroup::new("uda-brand", "", crate::icons::spec("readMode")), |ui| {
        t::scope(ui, |ui| {
            if state.logo.is_none() && state.logo_error.is_none() && !ui.is_sizing_pass() {
                match super::load_logo(ui.ctx()) {
                    Ok(texture) => state.logo = Some(texture),
                    Err(error) => state.logo_error = Some(error.to_string()),
                }
            }
            ui.set_min_width(200.0);
            if let Some(texture) = &state.logo {
                super::logo(ui, texture, 200.0);
            } else {
                ui.allocate_space(vec2(200.0, 51.0));
                if state.logo_error.is_some() {
                    ui.label("Không tải được logo UDA Quest.");
                }
            }
        });
    });
    row.group(RibbonGroup::new("uda-navigation", "", crate::icons::spec("readMode")), |ui| {
        t::scope(ui, |ui| {
            ui.horizontal(|ui| {
                if navigation(ui, "Danh sách bài", Icon::Book, true, state.visible && !state.collapsed).clicked() && !ui.is_sizing_pass() {
                    state.visible = true;
                    state.collapsed = false;
                }
                for (label, icon) in [("Xem mẫu", Icon::Play), ("Làm theo", Icon::Pointer), ("Thử thách", Icon::Trophy)] {
                    navigation(ui, label, icon, false, false).on_disabled_hover_text("Chọn bài học để sử dụng chế độ này.");
                }
            });
        });
    });
    row.group(RibbonGroup::new("uda-progress", "", crate::icons::spec("readMode")), |ui| {
        t::scope(ui, |ui| {
            ui.set_width(180.0);
            ui.with_layout(Layout::top_down(Align::Min), |ui| {
            if let Some(progress) = &state.progress {
                ui.label(RichText::new(format!("Lv. {}", progress.level)).size(t::LESSON_TITLE).strong().color(t::PRIMARY));
                components::progress(ui, progress.xp, progress.target);
            } else {
                ui.label(RichText::new("Level / XP").strong().color(t::TEXT));
                ui.label(RichText::new("Chưa khởi tạo").color(t::MUTED));
                ui.label(RichText::new("Chưa có dữ liệu").size(t::SUPPORTING).color(t::MUTED));
            }
            });
        });
    });
}

fn navigation(ui: &mut Ui, label: &str, icon: Icon, enabled: bool, selected: bool) -> egui::Response {
    ui.style_mut().visuals.selection.bg_fill = t::SOFT_GREEN;
    ui.style_mut().visuals.widgets.inactive.weak_bg_fill = t::BACKGROUND;
    ui.style_mut().visuals.widgets.hovered.weak_bg_fill = t::SOFT_GREEN;
    let response = ui.add_enabled(
        enabled,
        egui::Button::new(RichText::new(format!("\n\n{label}")).size(t::BODY).strong().color(if enabled { t::TEXT } else { t::MUTED }))
            .selected(selected)
            .min_size(vec2(92.0, 70.0)),
    );
    let rect = egui::Rect::from_center_size(egui::pos2(response.rect.center().x, response.rect.top() + 22.0), vec2(t::ICON, t::ICON));
    icons::paint(ui.painter(), rect, icon, if enabled { t::PRIMARY } else { t::MUTED });
    response
}

pub(crate) fn panel(ui: &mut Ui, state: &mut QuestUi) {
    if !state.visible {
        return;
    }
    let width = if state.collapsed { 44.0_f32.min(ui.available_width() * 0.2) } else { ui.available_width() / 3.0 };
    egui::Panel::right("uda-quest-panel").exact_size(width).resizable(false)
        .frame(egui::Frame::new().fill(t::BACKGROUND).stroke(egui::Stroke::new(1.0, t::BORDER)).corner_radius(t::RADIUS))
        .show(ui, |ui| {
            t::scope(ui, |ui| {
                if state.collapsed {
                    if ui.button(RichText::new("‹").color(t::PRIMARY)).on_hover_text("Mở UDA Quest").clicked() {
                        state.collapsed = false;
                    }
                    return;
                }
                // Reserve the footer first: it never belongs to the scrolling body.
                egui::Panel::bottom("uda-quest-footer").resizable(false)
                    .frame(egui::Frame::new().fill(t::BACKGROUND)).show(ui, |ui| {
                        components::footer(ui, |ui| {
                            ui.with_layout(Layout::top_down_justified(Align::Center), |ui| {
                                components::action(ui, "Danh sách bài", components::ActionStyle::Primary, false)
                                    .on_disabled_hover_text("Danh sách bài học chưa sẵn sàng.");
                            });
                        });
                    });
                egui::Panel::top("uda-quest-header").resizable(false)
                    .frame(egui::Frame::new().fill(t::SOFT_GREEN).inner_margin(t::SPACE)).show(ui, |ui| {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.button(RichText::new("›").color(t::PRIMARY)).on_hover_text("Thu gọn UDA Quest").clicked() {
                                state.collapsed = true;
                            }
                            ui.with_layout(Layout::top_down(Align::Min), |ui| {
                                ui.horizontal(|ui| {
                                    let (rect, _) = ui.allocate_exact_size(vec2(t::ICON, t::ICON), egui::Sense::hover());
                                    icons::paint(ui.painter(), rect, Icon::Book, t::PRIMARY);
                                    components::section_header(ui, "Bài học", "Chưa chọn bài học");
                                });
                            });
                        });
                    });
                egui::ScrollArea::vertical().id_salt("uda-empty-scroll").auto_shrink([false, false]).show(ui, |ui| {
                    ui.set_min_height(ui.available_height());
                    ui.add_space((ui.available_height() * 0.16).max(t::SPACE));
                    ui.vertical_centered(|ui| {
                        empty_illustration(ui);
                        ui.add_space(t::PADDING as f32);
                        ui.label(RichText::new("Chọn một bài học để bắt đầu").size(t::LESSON_TITLE).strong().color(t::TEXT));
                        ui.add(egui::Label::new(RichText::new("Xem danh sách bài và lựa chọn nội dung bạn muốn thực hành.").size(t::BODY).color(t::MUTED)).wrap());
                    });
                });
            });
        });
}

fn empty_illustration(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(104.0, 96.0), egui::Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect.shrink(4.0), t::RADIUS, t::SOFT_GREEN);
    for y in [26.0, 48.0, 70.0] {
        let center = rect.min + vec2(26.0, y);
        painter.circle_filled(center, 7.0, t::PRIMARY);
        painter.line_segment([center + vec2(-3.0, 0.0), center + vec2(-1.0, 3.0)], egui::Stroke::new(1.5, t::BACKGROUND));
        painter.line_segment([center + vec2(-1.0, 3.0), center + vec2(4.0, -3.0)], egui::Stroke::new(1.5, t::BACKGROUND));
        painter.line_segment([rect.min + vec2(43.0, y), rect.min + vec2(82.0, y)], egui::Stroke::new(4.0, t::BORDER));
    }
}
