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
        (t::surface(), t::muted(), t::border())
    } else { match kind {
        ActionStyle::Primary => (t::accent(), Color32::WHITE, t::accent()),
        ActionStyle::Confirm => (t::primary(), Color32::WHITE, t::primary()),
        ActionStyle::Secondary => (t::background(), t::text(), t::primary()),
        ActionStyle::Ghost => (t::soft_green(), t::text(), t::soft_green()),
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
        ui.add_enabled(enabled, egui::Button::new(RichText::new(label).size(t::body()).strong().color(ink)).min_size(egui::vec2(0.0, t::action_height())))
    })
    .inner
}

pub fn card<R>(ui: &mut Ui, render: impl FnOnce(&mut Ui) -> R) -> egui::InnerResponse<R> {
    egui::Frame::new()
        .fill(t::background())
        .stroke(egui::Stroke::new(1.0, t::border()))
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
        LessonStatus::NotStarted => ("Chưa học", t::surface(), t::muted()),
        LessonStatus::InProgress => ("Đang học", t::soft_orange(), t::accent()),
        LessonStatus::Completed => ("Đã hoàn thành", t::soft_green(), t::primary()),
        LessonStatus::Locked => ("Chưa mở khóa", t::surface(), t::muted()),
    };
    egui::Frame::new()
        .fill(fill)
        .corner_radius(20)
        .inner_margin(egui::Margin::symmetric(12, 4))
        .show(ui, |ui| ui.label(RichText::new(label).size(t::supporting()).color(ink)))
        .inner
}

/// None means there is no approved threshold, rather than a fabricated percentage.
pub fn progress(ui: &mut Ui, current: u32, target: Option<u32>) {
    if let Some(target) = target.filter(|v| *v > 0) {
        ui.label(RichText::new(format!("XP: {current} / {target}")).size(t::supporting()).color(t::muted()));
        ui.add(egui::ProgressBar::new((current as f32 / target as f32).clamp(0.0, 1.0)).fill(t::primary()).desired_width(ui.available_width()));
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
        CriterionState::Pending => ("—", "Chưa kiểm tra", t::muted()),
        CriterionState::Passed => ("✓", "Đạt", t::primary()),
        CriterionState::Failed => ("×", "Chưa đạt", t::error()),
    };
    egui::Frame::new().fill(match state { CriterionState::Passed => t::soft_green(), CriterionState::Failed => Color32::from_rgb(255, 235, 235), CriterionState::Pending => t::surface() }).corner_radius(t::RADIUS).inner_margin(t::space()).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(mark).strong().color(ink));
            ui.label(label);
            ui.label(RichText::new(result).strong().color(ink));
        });
    });
}

pub fn feedback(ui: &mut Ui, title: &str, message: &str, failed: bool) {
    egui::Frame::new().fill(if failed { t::soft_orange() } else { t::soft_green() }).corner_radius(t::RADIUS).inner_margin(t::PADDING).show(ui, |ui| {
        ui.label(RichText::new(title).size(t::group_title()).strong().color(if failed { t::error() } else { t::primary() }));
        ui.label(message);
    });
}

pub fn mode_card(ui: &mut Ui, title: &str, description: &str, icon: super::icons::Icon, guided: bool, enabled: bool) -> Response {
    let mut text = egui::text::LayoutJob::default();
    text.append(
        &format!("{title}\n"),
        0.0,
        egui::TextFormat {
            font_id: egui::FontId::new(t::lesson_title(), egui::FontFamily::Name("semibold".into())),
            color: t::text(),
            ..Default::default()
        },
    );
    text.append(description, 0.0, egui::TextFormat { font_id: egui::FontId::proportional(t::body()), color: t::text(), ..Default::default() });
    let symbol = egui::Atom::paint(egui::vec2(t::icon(), t::icon()), move |ui, args| {
        super::icons::paint(ui.painter(), args.rect, icon, if guided { t::accent() } else { t::primary() });
    });
    ui.add_enabled(
        enabled,
        egui::Button::new((symbol, text))
            .right_text("›")
            .wrap()
            .fill(if guided { t::soft_orange() } else { t::soft_green() })
            .stroke(egui::Stroke::new(1.0, t::border()))
            .min_size(egui::vec2(ui.available_width(), 52.0)),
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
        StepState::Pending => (t::background(), t::muted(), number.to_string()),
        StepState::Current => (t::soft_green(), t::primary(), number.to_string()),
        StepState::Completed => (t::background(), t::primary(), "✓".to_owned()),
    };
    egui::Frame::new().fill(fill).stroke(egui::Stroke::new(1.0, if matches!(state, StepState::Current) { t::primary() } else { t::border() })).corner_radius(t::RADIUS).inner_margin(t::gap()).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal_top(|ui| {
            let (rect, _) = ui.allocate_exact_size(egui::vec2(30.0, 30.0), egui::Sense::hover());
            let active = !matches!(state, StepState::Pending);
            ui.painter().circle_filled(rect.center(), 15.0, if active { t::primary() } else { t::surface() });
            ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, marker, egui::FontId::proportional(t::body()), if active { Color32::WHITE } else { ink });
            ui.vertical(|ui| {
                ui.label(RichText::new(format!("Bước {number}: {title}")).size(t::group_title()).strong().color(ink));
                ui.label(description);
            });
        });
    });
}

pub fn section_header(ui: &mut Ui, title: &str, subtitle: &str) {
    egui::Frame::new().fill(t::soft_green()).inner_margin(t::PADDING).show(ui, |ui| {
        ui.label(RichText::new(title).size(t::panel_title()).strong().color(t::text()));
        ui.label(RichText::new(subtitle).size(t::supporting()).color(t::muted()));
    });
}

/// Caller places this after its bounded ScrollArea, keeping actions outside scrolling content.
pub fn footer<R>(ui: &mut Ui, render: impl FnOnce(&mut Ui) -> R) -> egui::InnerResponse<R> {
    egui::Frame::new().fill(t::background()).inner_margin(t::PADDING).show(ui, render)
}

/// Displays evidence supplied by the application; it does not calculate score or rewards.
pub fn score(ui: &mut Ui, earned: u32, maximum: u32, awarded_xp: u32) {
    card(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(format!("Điểm số: {earned} / {maximum}")).size(t::lesson_title()).strong().color(t::primary()));
            ui.label(RichText::new(format!("+{awarded_xp} XP")).size(t::group_title()).strong().color(t::accent()));
        });
    });
}
