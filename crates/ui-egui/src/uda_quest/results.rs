//! Result presentation. Preview routes never create an assessment or award XP.
use egui::{RichText, Ui};
use super::{components::{self, ActionStyle, CriterionState}, tokens as t};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Outcome { Passed, Failed }

pub(super) struct CriterionView<'a> {
    pub label: &'a str,
    pub state: CriterionState,
    pub points: Option<(u32, u32)>,
}

pub(super) struct ResultView<'a> {
    pub outcome: Outcome,
    pub score: Option<(u32, u32)>,
    pub xp: Option<u32>,
    pub criteria: &'a [CriterionView<'a>],
    pub feedback: Option<&'a str>,
}

pub(super) fn body(ui: &mut Ui, view: &ResultView<'_>) {
    let passed = view.outcome == Outcome::Passed;
    let ink = if passed { t::primary() } else { t::error() };
    let fill = if passed { t::soft_green() } else { egui::Color32::from_rgb(255, 235, 235) };
    egui::Frame::new().inner_margin(t::PADDING).show(ui, |ui| {
        ui.set_width(ui.available_width());
        egui::Frame::new().fill(fill).corner_radius(t::RADIUS).inner_margin(t::PADDING).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                let (rect, _) = ui.allocate_exact_size(egui::vec2(36.0, 36.0), egui::Sense::hover());
                let painter = ui.painter();
                painter.circle_filled(rect.center(), 17.0, ink);
                let c = rect.center();
                let stroke = egui::Stroke::new(2.5, egui::Color32::WHITE);
                if passed {
                    painter.line_segment([c + egui::vec2(-7.0, 0.0), c + egui::vec2(-2.0, 5.0)], stroke);
                    painter.line_segment([c + egui::vec2(-2.0, 5.0), c + egui::vec2(8.0, -6.0)], stroke);
                } else {
                    painter.line_segment([c + egui::vec2(-6.0, -6.0), c + egui::vec2(6.0, 6.0)], stroke);
                    painter.line_segment([c + egui::vec2(-6.0, 6.0), c + egui::vec2(6.0, -6.0)], stroke);
                }
                ui.label(RichText::new(if passed { "Hoàn thành bài học!" } else { "Chưa đạt yêu cầu" }).size(t::lesson_title()).strong().color(ink));
            });
            ui.horizontal_wrapped(|ui| {
                let score = view.score.map_or("Điểm: —".to_owned(), |(earned, maximum)| format!("Điểm: {earned} / {maximum}"));
                ui.label(RichText::new(score).size(t::lesson_title()).strong().color(ink));
                let xp = view.xp.map_or("XP: —".to_owned(), |xp| format!("+{xp} XP"));
                egui::Frame::new().fill(t::soft_orange()).corner_radius(t::RADIUS).inner_margin(t::space()).show(ui, |ui| {
                    ui.label(RichText::new(xp).strong().color(t::text()));
                });
            });
        });
        ui.label(RichText::new(if passed { "Tiêu chí đánh giá" } else { "Kết quả đánh giá" }).size(t::group_title()).strong().color(t::text()));
        components::card(ui, |ui| {
            ui.set_width(ui.available_width());
            for item in view.criteria {
                components::criterion(ui, item.label, item.state);
                if let Some((earned, maximum)) = item.points {
                    ui.label(RichText::new(format!("{earned} / {maximum}")).size(t::supporting()).color(t::muted()));
                }
            }
        });
        if let Some(feedback) = view.feedback {
            egui::Frame::new().fill(t::soft_orange()).corner_radius(t::RADIUS).inner_margin(t::PADDING).show(ui, |ui| {
                ui.label(RichText::new("Phản hồi").strong().color(ink));
                ui.label(RichText::new(feedback).color(t::text()));
            });
        }
    });
}

pub(super) fn preview(ui: &mut Ui, outcome: Outcome) {
    ui.label(RichText::new("XEM TRƯỚC GIAO DIỆN • Không phải kết quả học tập").size(t::supporting()).strong().color(t::muted()));
    // Explicit visual fixtures only: these never enter learner progress or assessment storage.
    let title_state = if outcome == Outcome::Passed { CriterionState::Passed } else { CriterionState::Failed };
    let criteria = [
        CriterionView { label: "In đậm tiêu đề theo yêu cầu", state: title_state, points: None },
        CriterionView { label: "Giữ nguyên nội dung văn bản", state: CriterionState::Passed, points: None },
        CriterionView { label: "Giữ nguyên các định dạng khác", state: CriterionState::Passed, points: None },
    ];
    body(ui, &ResultView { outcome, score: None, xp: None, criteria: &criteria, feedback: if outcome == Outcome::Failed { Some("Ví dụ phản hồi: Chưa in đậm toàn bộ tiêu đề. Kiểm tra lại định dạng và thử lại.") } else { None } });
}

pub(super) fn preview_footer(ui: &mut Ui, outcome: Outcome) -> bool {
    let mut back = false;
    ui.horizontal_wrapped(|ui| {
        if outcome == Outcome::Failed {
            components::action(ui, "Làm lại", ActionStyle::Secondary, false);
        }
        back = components::action(ui, "Về danh sách", ActionStyle::Secondary, true).clicked();
        if outcome == Outcome::Passed {
            components::action(ui, "Bài tiếp theo", ActionStyle::Confirm, false);
        }
    });
    back
}
