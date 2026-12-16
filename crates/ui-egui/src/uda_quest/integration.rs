//! Ribbon and lesson navigation presentation. No lesson operations, grading or progress storage.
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

#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum Screen { #[default] Empty, List, Detail, Learning(super::learning::Mode), ResultPreview(super::results::Outcome) }

#[derive(Default)]
pub(crate) struct QuestUi {
    pub visible: bool,
    pub collapsed: bool,
    pub progress: Option<ProgressView>,
    screen: Screen,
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
            let logo_width = super::runtime::size("logo_width", 200.0, 100.0, 260.0);
            ui.set_min_width(logo_width);
            if let Some(texture) = &state.logo {
                super::logo(ui, texture, logo_width);
            } else {
                ui.allocate_space(vec2(logo_width, 51.0));
                if state.logo_error.is_some() {
                    ui.label("Không tải được logo UDA Quest.");
                }
            }
        });
    });
    row.group(RibbonGroup::new("uda-navigation", "", crate::icons::spec("readMode")), |ui| {
        t::scope(ui, |ui| {
            ui.horizontal(|ui| {
                if navigation(ui, "Danh sách bài", Icon::Book, true, state.visible && !state.collapsed && state.screen == Screen::List).clicked() && !ui.is_sizing_pass() {
                    state.visible = true;
                    state.collapsed = false;
                    state.screen = Screen::List;
                }
                for (mode, icon) in [(super::learning::Mode::Demo, Icon::Play), (super::learning::Mode::Guided, Icon::Pointer), (super::learning::Mode::Challenge, Icon::Trophy)] {
                    let enabled = matches!(state.screen, Screen::Detail | Screen::Learning(_) | Screen::ResultPreview(_));
                    if navigation(ui, mode.title(), icon, enabled, state.screen == Screen::Learning(mode)).clicked() && !ui.is_sizing_pass() {
                        state.screen = Screen::Learning(mode);
                        state.visible = true;
                        state.collapsed = false;
                    }
                }
            });
        });
    });
    row.group(RibbonGroup::new("uda-progress", "", crate::icons::spec("readMode")), |ui| {
        t::scope(ui, |ui| {
            ui.set_width(180.0);
            ui.with_layout(Layout::top_down(Align::Min), |ui| {
            if let Some(progress) = &state.progress {
                ui.label(RichText::new(format!("Lv. {}", progress.level)).size(t::lesson_title()).strong().color(t::primary()));
                components::progress(ui, progress.xp, progress.target);
            } else {
                ui.label(RichText::new("Lv. —").size(t::lesson_title()).strong().color(t::muted()));
                ui.label(RichText::new("XP: —").size(t::body()).color(t::muted()));
            }
            });
        });
    });
}

fn navigation(ui: &mut Ui, label: &str, icon: Icon, enabled: bool, selected: bool) -> egui::Response {
    let width = super::runtime::size("navigation_width", 108.0, 76.0, 120.0);
    let (rect, response) = ui.allocate_exact_size(vec2(width, 70.0), if enabled { egui::Sense::click() } else { egui::Sense::hover() });
    let fill = if !enabled { t::surface() } else if selected || response.hovered() { t::soft_green() } else { t::background() };
    let ink = if enabled { t::text() } else { t::muted() };
    ui.painter().rect_filled(rect, t::RADIUS, fill);
    ui.painter().rect_stroke(rect, t::RADIUS, egui::Stroke::new(1.0, t::border()), egui::StrokeKind::Inside);
    let icon_rect = egui::Rect::from_center_size(egui::pos2(rect.center().x, rect.top() + 23.0), vec2(t::icon(), t::icon()));
    icons::paint(ui.painter(), icon_rect, icon, ink);
    ui.painter().text(egui::pos2(rect.center().x, rect.bottom() - 15.0), egui::Align2::CENTER_CENTER, label, egui::FontId::proportional(t::body()), ink);
    response
}

pub(crate) fn panel(ui: &mut Ui, state: &mut QuestUi) {
    if !state.visible {
        return;
    }
    let width = if state.collapsed { 44.0_f32.min(ui.available_width() * 0.2) } else { ui.available_width() * super::runtime::size("panel_fraction", 1.0 / 3.0, 0.25, 0.4) };
    egui::Panel::right("uda-quest-panel").exact_size(width).resizable(false)
        .frame(egui::Frame::new().fill(t::background()).stroke(egui::Stroke::new(1.0, t::border())).corner_radius(t::RADIUS))
        .show(ui, |ui| {
            t::scope(ui, |ui| {
                if state.collapsed {
                    if ui.button(RichText::new("‹").color(t::primary())).on_hover_text("Mở UDA Quest").clicked() {
                        state.collapsed = false;
                    }
                    return;
                }
                // Reserve the footer first: it never belongs to the scrolling body.
                egui::Panel::bottom("uda-quest-footer").resizable(false)
                    .frame(egui::Frame::new().fill(t::background())).show(ui, |ui| {
                        components::footer(ui, |ui| {
                            ui.with_layout(Layout::top_down_justified(Align::Center), |ui| {
                                match state.screen {
                                    Screen::Learning(mode) => {
                                        super::learning::footer(ui, mode);
                                        if components::action(ui, "Quay lại bài học", components::ActionStyle::Secondary, true).clicked() {
                                            state.screen = Screen::Detail;
                                        }
                                    }
                                    Screen::Empty => {
                                        if components::action(ui, "Danh sách bài", components::ActionStyle::Primary, true).clicked() { state.screen = Screen::List; }
                                    }
                                    Screen::ResultPreview(outcome) => {
                                        if super::results::preview_footer(ui, outcome) { state.screen = Screen::List; }
                                        if components::action(ui, "Quay lại thử thách", components::ActionStyle::Secondary, true).clicked() {
                                            state.screen = Screen::Learning(super::learning::Mode::Challenge);
                                        }
                                    }
                                    Screen::Detail | Screen::List => {}
                                }
                            });
                        });
                    });
                egui::Panel::top("uda-quest-header").resizable(false)
                    .frame(egui::Frame::new().fill(t::soft_green()).inner_margin(t::PADDING)).show(ui, |ui| {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.button(RichText::new("›").color(t::primary())).on_hover_text("Thu gọn UDA Quest").clicked() {
                                state.collapsed = true;
                            }
                            ui.with_layout(Layout::top_down(Align::Min), |ui| {
                                ui.horizontal(|ui| {
                                    let (rect, _) = ui.allocate_exact_size(vec2(t::icon(), t::icon()), egui::Sense::hover());
                                    icons::paint(ui.painter(), rect, Icon::Book, t::primary());
                                    ui.vertical(|ui| {
                                        let (title, subtitle) = match state.screen {
                                            Screen::Empty => ("Bài học", "Chưa chọn bài học"),
                                            Screen::List => ("Danh sách bài học", "Tin học văn phòng – Microsoft Word"),
                                            Screen::Detail => ("Định dạng tiêu đề", "Chương 1 • Bài 1"),
                                            Screen::Learning(mode) => (mode.title(), "Định dạng tiêu đề • Bài minh họa"),
                                            Screen::ResultPreview(_) => ("Kết quả", "Định dạng tiêu đề • Xem trước"),
                                        };
                                        ui.label(RichText::new(title).size(t::panel_title()).strong().color(t::text()));
                                        ui.label(RichText::new(subtitle).size(t::supporting()).color(t::muted()));
                                    });
                                });
                            });
                        });
                    });
                egui::ScrollArea::vertical().id_salt(match state.screen { Screen::Empty => "uda-empty", Screen::List => "uda-list", Screen::Detail => "uda-detail", Screen::Learning(mode) => mode.title(), Screen::ResultPreview(_) => "uda-results-preview" }).auto_shrink([false, false]).show(ui, |ui| {
                    match state.screen {
                        Screen::List => {
                            if super::roadmap::list(ui) { state.screen = Screen::Detail; }
                            return;
                        }
                        Screen::Detail => {
                            if let Some(mode) = super::roadmap::detail(ui) { state.screen = Screen::Learning(mode); }
                            return;
                        }
                        Screen::Learning(mode) => {
                            super::learning::body(ui, mode);
                            if mode == super::learning::Mode::Challenge {
                                egui::Frame::new().inner_margin(t::PADDING).show(ui, |ui| {
                                    ui.separator();
                                    ui.label(RichText::new("Kiểm thử giao diện kết quả").strong().color(t::muted()));
                                    ui.horizontal_wrapped(|ui| {
                                        if ui.button("Xem trước: Đạt").clicked() { state.screen = Screen::ResultPreview(super::results::Outcome::Passed); }
                                        if ui.button("Xem trước: Chưa đạt").clicked() { state.screen = Screen::ResultPreview(super::results::Outcome::Failed); }
                                    });
                                });
                            }
                            return;
                        }
                        Screen::ResultPreview(outcome) => { super::results::preview(ui, outcome); return; }
                        Screen::Empty => {}
                    }
                    ui.set_min_height(ui.available_height());
                    ui.add_space((ui.available_height() * 0.22).max(t::space()));
                    ui.vertical_centered(|ui| {
                        ui.set_max_width(320.0);
                        empty_illustration(ui);
                        ui.add_space(t::PADDING as f32);
                        ui.label(RichText::new("Chọn một bài học để bắt đầu").size(t::lesson_title()).strong().color(t::text()));
                        ui.add(egui::Label::new(RichText::new("Xem danh sách bài và lựa chọn nội dung bạn muốn thực hành.").size(t::body()).color(t::muted())).wrap());
                    });
                });
            });
        });
}

fn empty_illustration(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(104.0, 96.0), egui::Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect.shrink(4.0), t::RADIUS, t::soft_green());
    for y in [26.0, 48.0, 70.0] {
        let center = rect.min + vec2(26.0, y);
        painter.circle_filled(center, 7.0, t::primary());
        painter.line_segment([center + vec2(-3.0, 0.0), center + vec2(-1.0, 3.0)], egui::Stroke::new(1.5, t::background()));
        painter.line_segment([center + vec2(-1.0, 3.0), center + vec2(4.0, -3.0)], egui::Stroke::new(1.5, t::background()));
        painter.line_segment([rect.min + vec2(43.0, y), rect.min + vec2(82.0, y)], egui::Stroke::new(4.0, t::border()));
    }
}

/// Screenshot fixtures only: this API does not exist in Release builds and never runs
/// on the normal app startup path. No learner state or real document is persisted.
#[cfg(debug_assertions)]
impl crate::WordApp {
    #[doc(hidden)]
    pub fn uda_quest_visual_scene(&mut self, scene: u8) -> bool {
        use super::{learning::Mode, results::Outcome};
        let screen = match scene {
            3 => Screen::List,
            4 => Screen::Empty,
            5 => Screen::List,
            6 => Screen::Detail,
            7 => Screen::Learning(Mode::Demo),
            8 => Screen::Learning(Mode::Guided),
            9 => Screen::Learning(Mode::Challenge),
            10 => Screen::ResultPreview(Outcome::Passed),
            11 => Screen::ResultPreview(Outcome::Failed),
            _ => return false,
        };
        self.ui.tab = TAB.into();
        self.ui.ribbon_collapsed = false;
        self.chrome.quest = QuestUi {
            visible: true,
            collapsed: false,
            progress: Some(ProgressView { level: 3, xp: 200, target: Some(500) }),
            screen,
            ..Default::default()
        };
        true
    }
}
