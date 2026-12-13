//! Stateless reusable views. Callers supply verified values and handle Responses as intents.
use super::tokens as t;
use egui::{Color32, Response, RichText, Ui};

#[derive(Clone, Copy)]
pub enum ActionStyle {
    Primary,
    Secondary,
    Ghost,
    Confirm,
}

pub fn action(ui: &mut Ui, label: &str, kind: ActionStyle, enabled: bool) -> Response {
    let (fill, ink, border) = if !enabled {
        (t::SURFACE, t::MUTED, t::BORDER)
    } else { match kind {
        ActionStyle::Primary => (t::ACCENT, Color32::WHITE, t::ACCENT),
        ActionStyle::Confirm => (t::PRIMARY, Color32::WHITE, t::PRIMARY),
        ActionStyle::Secondary => (t::BACKGROUND, t::TEXT, t::PRIMARY),
        ActionStyle::Ghost => (t::SOFT_GREEN, t::TEXT, t::SOFT_GREEN),
    }};
    ui.scope(|ui| {
        let style = ui.style_mut();
        style.visuals.override_text_color = None;
        for (widget, factor) in
            [(&mut style.visuals.widgets.inactive, 1.0), (&mut style.visuals.widgets.hovered, 0.94), (&mut style.visuals.widgets.active, 0.86)]
        {
            widget.bg_fill = fill.gamma_multiply(factor);
            widget.weak_bg_fill = widget.bg_fill;
            widget.bg_stroke = egui::Stroke::new(1.0, border);
            widget.fg_stroke.color = ink;
        }
        ui.add_enabled(enabled, egui::Button::new(RichText::new(label).size(t::BODY).strong().color(ink)).min_size(egui::vec2(0.0, t::ACTION_HEIGHT)))
    })
    .inner
}

pub fn card<R>(ui: &mut Ui, render: impl FnOnce(&mut Ui) -> R) -> egui::InnerResponse<R> {
    egui::Frame::new()
        .fill(t::BACKGROUND)
        .stroke(egui::Stroke::new(1.0, t::BORDER))
        .corner_radius(t::RADIUS)
        .inner_margin(t::PADDING)
        .show(ui, render)
}

#[derive(Clone, Copy)]
pub enum LessonStatus {
    NotStarted,
    InProgress,
    Completed,
    Locked,
}

pub fn status(ui: &mut Ui, status: LessonStatus) -> Response {
    let (label, fill, ink) = match status {
        LessonStatus::NotStarted => ("Chưa học", t::SURFACE, t::MUTED),
        LessonStatus::InProgress => ("Đang học", t::SOFT_ORANGE, t::ACCENT),
        LessonStatus::Completed => ("Đã hoàn thành", t::SOFT_GREEN, t::PRIMARY),
        LessonStatus::Locked => ("Chưa mở khóa", t::SURFACE, t::MUTED),
    };
    egui::Frame::new()
        .fill(fill)
        .corner_radius(20)
        .inner_margin(egui::Margin::symmetric(12, 4))
        .show(ui, |ui| ui.label(RichText::new(label).size(t::SUPPORTING).color(ink)))
        .inner
}

/// None means there is no approved threshold, rather than a fabricated percentage.
pub fn progress(ui: &mut Ui, current: u32, target: Option<u32>) {
    if let Some(target) = target.filter(|v| *v > 0) {
        ui.label(RichText::new(format!("XP: {current} / {target}")).strong());
        ui.add(egui::ProgressBar::new((current as f32 / target as f32).clamp(0.0, 1.0)).fill(t::PRIMARY).show_percentage());
    } else {
        ui.label(format!("XP: {current}"));
    }
}

#[derive(Clone, Copy)]
pub enum CriterionState {
    Pending,
    Passed,
    Failed,
}

pub fn criterion(ui: &mut Ui, label: &str, state: CriterionState) {
    let (mark, result, ink) = match state {
        CriterionState::Pending => ("—", "Chưa kiểm tra", t::MUTED),
        CriterionState::Passed => ("✓", "Đạt", t::PRIMARY),
        CriterionState::Failed => ("×", "Chưa đạt", t::ERROR),
    };
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(mark).color(ink));
        ui.label(label);
        ui.label(RichText::new(result).color(ink));
    });
}

pub fn feedback(ui: &mut Ui, title: &str, message: &str, failed: bool) {
    egui::Frame::new().fill(if failed { t::SOFT_ORANGE } else { t::SOFT_GREEN }).corner_radius(t::RADIUS).inner_margin(t::PADDING).show(ui, |ui| {
        ui.label(RichText::new(title).size(t::GROUP_TITLE).strong().color(if failed { t::ERROR } else { t::PRIMARY }));
        ui.label(message);
    });
}

pub fn mode_card(ui: &mut Ui, title: &str, description: &str, icon: super::icons::Icon, guided: bool, enabled: bool) -> Response {
    let mut text = egui::text::LayoutJob::default();
    text.append(
        &format!("{title}\n"),
        0.0,
        egui::TextFormat {
            font_id: egui::FontId::new(t::LESSON_TITLE, egui::FontFamily::Name("semibold".into())),
            color: t::TEXT,
            ..Default::default()
        },
    );
    text.append(description, 0.0, egui::TextFormat { font_id: egui::FontId::proportional(t::BODY), color: t::TEXT, ..Default::default() });
    let symbol = egui::Atom::paint(egui::vec2(t::ICON, t::ICON), move |ui, args| {
        super::icons::paint(ui.painter(), args.rect, icon, if guided { t::ACCENT } else { t::PRIMARY });
    });
    ui.add_enabled(
        enabled,
        egui::Button::new((symbol, text))
            .right_text("›")
            .wrap()
            .fill(if guided { t::SOFT_ORANGE } else { t::SOFT_GREEN })
            .stroke(egui::Stroke::new(1.0, t::BORDER))
            .min_size(egui::vec2(ui.available_width(), 64.0)),
    )
}

/// Current state comes from the controller; rendering never advances a step.
#[derive(Clone, Copy)]
pub enum StepState {
    Pending,
    Current,
    Completed,
}

pub fn step(ui: &mut Ui, number: usize, title: &str, description: &str, state: StepState) {
    let (fill, ink, marker) = match state {
        StepState::Pending => (t::BACKGROUND, t::MUTED, number.to_string()),
        StepState::Current => (t::SOFT_GREEN, t::PRIMARY, number.to_string()),
        StepState::Completed => (t::BACKGROUND, t::PRIMARY, "✓".to_owned()),
    };
    egui::Frame::new().fill(fill).corner_radius(t::RADIUS).inner_margin(t::GAP).show(ui, |ui| {
        ui.horizontal_top(|ui| {
            ui.label(RichText::new(marker).size(t::ICON).color(ink));
            ui.vertical(|ui| {
                ui.label(RichText::new(format!("Bước {number}: {title}")).size(t::GROUP_TITLE).strong().color(ink));
                ui.label(description);
            });
        });
    });
}

pub fn section_header(ui: &mut Ui, title: &str, subtitle: &str) {
    egui::Frame::new().fill(t::SOFT_GREEN).inner_margin(t::PADDING).show(ui, |ui| {
        ui.label(RichText::new(title).size(t::PANEL_TITLE).strong().color(t::TEXT));
        ui.label(RichText::new(subtitle).size(t::SUPPORTING).color(t::MUTED));
    });
}

/// Caller places this after its bounded ScrollArea, keeping actions outside scrolling content.
pub fn footer<R>(ui: &mut Ui, render: impl FnOnce(&mut Ui) -> R) -> egui::InnerResponse<R> {
    egui::Frame::new().fill(t::BACKGROUND).inner_margin(t::PADDING).show(ui, render)
}

/// Displays evidence supplied by the application; it does not calculate score or rewards.
pub fn score(ui: &mut Ui, earned: u32, maximum: u32, awarded_xp: u32) {
    card(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(format!("Điểm số: {earned} / {maximum}")).size(t::LESSON_TITLE).strong().color(t::PRIMARY));
            ui.label(RichText::new(format!("+{awarded_xp} XP")).size(t::GROUP_TITLE).strong().color(t::ACCENT));
        });
    });
}
