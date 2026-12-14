//! P3.06: presentation-only roadmap and sample detail; no fabricated learner progress.
use egui::{RichText, Ui, vec2};
use super::{components, icons::Icon, tokens as t};

pub(super) fn list(ui: &mut Ui) -> bool {
    let mut selected = false;
    egui::Frame::new().inner_margin(t::PADDING).show(ui, |ui| {
        ui.set_width(ui.available_width());
        components::card(ui, |ui| {
            ui.label(RichText::new("Tiến độ học phần").strong().color(t::text()));
            ui.label(RichText::new("Chưa có dữ liệu tiến độ").size(t::supporting()).color(t::muted()));
        });
        ui.add_space(t::space());
        for i in 1..=3 {
            egui::Frame::new().fill(t::soft_green()).corner_radius(t::RADIUS).inner_margin(t::space()).show(ui, |ui| {
                ui.set_width(ui.available_width());
                egui::CollapsingHeader::new(RichText::new(format!("Buổi {i}")).size(t::group_title()).strong().color(t::text()))
                    .id_salt(("quest-session", i)).default_open(i == 1).show(ui, |ui| {
                        if i == 1 {
                            let label = RichText::new("○  Định dạng tiêu đề  ›\nBài minh họa giao diện").size(t::body()).color(t::text());
                            if ui.add(egui::Button::new(label).wrap().fill(t::background()).min_size(vec2(ui.available_width(), 56.0))).clicked() {
                                selected = true;
                            }
                        }
                        ui.label(RichText::new("Nội dung chính thức chưa được duyệt").size(t::supporting()).color(t::muted()));
                    });
            });
            ui.add_space(t::space());
        }
    });
    selected
}

pub(super) fn detail(ui: &mut Ui) -> Option<super::learning::Mode> {
    use super::learning::Mode;
    let mut chosen = None;
    egui::Frame::new().inner_margin(t::PADDING).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(RichText::new("Mục tiêu").size(t::group_title()).strong().color(t::primary()));
        ui.label(RichText::new("Biết cách sử dụng công cụ In đậm (Bold) để định dạng tiêu đề trong Word.").color(t::text()));
        ui.add_space(t::space());
        ui.label(RichText::new("Yêu cầu").size(t::group_title()).strong().color(t::primary()));
        ui.label(RichText::new("• In đậm toàn bộ tiêu đề “BÁO CÁO THỰC TẬP”.").color(t::text()));
        ui.label(RichText::new("• Giữ nguyên nội dung và định dạng hai đoạn còn lại.").color(t::text()));
        ui.add_space(t::gap());
        for (mode, title, description, icon, guided) in [
            (Mode::Demo, "Xem mẫu", "Quan sát máy thực hiện nhiệm vụ.", Icon::Play, false),
            (Mode::Guided, "Làm theo", "Thực hành từng bước với hướng dẫn.", Icon::Pointer, true),
            (Mode::Challenge, "Thử thách", "Tự thực hiện và nhận điểm đánh giá.", Icon::Trophy, false),
        ] {
            if components::mode_card(ui, title, description, icon, guided, true).clicked() { chosen = Some(mode); }
        }
        ui.add_space(t::space());
        components::card(ui, |ui| {
            ui.label(RichText::new("Thành tích tốt nhất").strong().color(t::text()));
            ui.label(RichText::new("Chưa có kết quả đánh giá").size(t::supporting()).color(t::muted()));
        });
        ui.label(RichText::new("Nội dung minh họa từ mockup, chưa phải bài tập chính thức.").size(t::supporting()).color(t::muted()));
    });
    chosen
}
