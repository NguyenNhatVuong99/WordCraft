//! Learning screen previews. Document actions and assessment are not wired yet.
use egui::{RichText, Ui};
use super::{components::{self, ActionStyle, StepState}, tokens as t};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Mode { Demo, Guided, Challenge }

impl Mode {
    pub(super) fn title(self) -> &'static str {
        match self { Self::Demo => "Xem mẫu", Self::Guided => "Làm theo", Self::Challenge => "Thử thách" }
    }
}

pub(super) fn body(ui: &mut Ui, mode: Mode) {
    egui::Frame::new().inner_margin(t::PADDING).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(RichText::new("Xem trước giao diện • Chưa kết nối tài liệu thực hành").size(t::supporting()).color(t::muted()));
        match mode {
            Mode::Demo | Mode::Guided => {
                components::card(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new("Tiến độ").size(t::group_title()).strong().color(t::text()));
                        ui.label(RichText::new("0 / 3 bước").color(t::muted()));
                    });
                    ui.add(egui::ProgressBar::new(0.0).fill(t::primary()).desired_width(ui.available_width()));
                });
                let (title, description) = if mode == Mode::Demo {
                    ("Trình diễn", "Quan sát cách chọn tiêu đề và áp dụng In đậm.")
                } else {
                    ("Hướng dẫn", "Chọn tiêu đề, sau đó nhấn Ctrl + B hoặc chọn In đậm.")
                };
                ui.add_space(t::space());
                components::feedback(ui, title, description, false);
                ui.add_space(t::space());
                ui.label(RichText::new("Các bước thực hiện").size(t::group_title()).strong().color(t::text()));
                for (i, (title, description)) in [
                    ("Chọn tiêu đề", "BÁO CÁO THỰC TẬP"),
                    ("Áp dụng In đậm", "Ctrl + B hoặc nút Bold"),
                    ("Kiểm tra kết quả", "Giữ nguyên phần văn bản còn lại"),
                ].into_iter().enumerate() {
                    components::step(ui, i + 1, title, description, StepState::Pending);
                }
                if mode == Mode::Guided {
                    egui::Frame::new().fill(t::soft_orange()).corner_radius(t::RADIUS).inner_margin(t::space()).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(RichText::new("Gợi ý").size(t::group_title()).strong().color(t::accent()));
                        ui.label("Bạn có thể nhấn Ctrl + B để in đậm nhanh.");
                    });
                }
            }
            Mode::Challenge => {
                egui::Frame::new().fill(t::soft_orange()).stroke(egui::Stroke::new(1.0, t::accent())).corner_radius(t::RADIUS).inner_margin(t::PADDING).show(ui, |ui| { ui.set_width(ui.available_width()); ui.label(RichText::new("Yêu cầu").size(t::lesson_title()).strong().color(t::accent())); ui.label("• In đậm toàn bộ tiêu đề “BÁO CÁO THỰC TẬP”."); ui.label("• Giữ nguyên nội dung và các định dạng khác của văn bản."); });
                ui.label(RichText::new("Hãy hoàn thành thử thách này một cách độc lập.").color(t::text()));
            }
        }
    });
}

pub(super) fn footer(ui: &mut Ui, mode: Mode) {
    match mode {
        Mode::Demo => {
            ui.horizontal_wrapped(|ui| {
                components::action(ui, "Phát / Tạm dừng", ActionStyle::Secondary, false);
                components::action(ui, "Xem lại", ActionStyle::Ghost, false);
                ui.add_enabled(false, egui::Button::new("Tốc độ: 1×"));
            });
        }
        Mode::Guided => {
            components::action(ui, "Kiểm tra bước này", ActionStyle::Confirm, false);
        }
        Mode::Challenge => {
            ui.horizontal_wrapped(|ui| {
                components::action(ui, "Làm lại", ActionStyle::Secondary, false);
                components::action(ui, "Nộp bài", ActionStyle::Primary, false);
            });
        }
    }
}
