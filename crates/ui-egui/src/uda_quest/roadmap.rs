//! P3.06: presentation-only roadmap and sample detail; no fabricated learner progress.
use egui::{RichText, Ui, vec2};
use super::{components, icons::Icon, tokens as t};

pub(super) fn list(ui: &mut Ui) -> bool {
    let mut selected = false;
    egui::Frame::new().inner_margin(t::PADDING).show(ui, |ui| {
        ui.set_width(ui.available_width());
        components::card(ui, |ui| {
            ui.label(RichText::new("Tiến độ học phần").strong().color(t::text()));
            ui.label(RichText::new("— / — bài").size(t::supporting()).color(t::muted()));
        });
        ui.add_space(t::space());
        for (i, chapter) in ["Soạn thảo văn bản", "Chèn đối tượng", "Thiết kế trang", "In ấn và chia sẻ"].into_iter().enumerate() {
            egui::Frame::new().fill(if i == 0 { t::soft_green() } else { t::surface() }).corner_radius(t::RADIUS).inner_margin(t::space()).show(ui, |ui| {
                ui.set_width(ui.available_width());
                egui::CollapsingHeader::new(RichText::new(format!("Chương {}: {chapter}", i + 1)).size(t::group_title()).strong().color(t::text()))
                    .id_salt(("quest-session", i)).default_open(i == 0).show(ui, |ui| {
                        if i == 0 {
                            let label = RichText::new("○  Bài 1: Định dạng tiêu đề  ›\nIn đậm, định dạng chữ cơ bản").size(t::body()).color(t::text());
                            if ui.add(egui::Button::new(label).wrap().fill(t::background()).min_size(vec2(ui.available_width(), 56.0))).clicked() {
                                selected = true;
                            }
                        }
                        if i == 0 { for title in ["Bài 2: Định dạng đoạn văn", "Bài 3: Đánh sách và ký hiệu", "Bài 4: Chèn hình ảnh", "Bài 5: Tạo bảng"] { ui.add_enabled(false, egui::Button::new(title).min_size(vec2(ui.available_width(), 32.0))); } }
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
            ui.label(RichText::new("— / 10     ·     — XP").size(t::supporting()).color(t::muted()));
        });
        ui.label(RichText::new("Nội dung minh họa từ mockup, chưa phải bài tập chính thức.").size(t::supporting()).color(t::muted()));
    });
    chosen
}
