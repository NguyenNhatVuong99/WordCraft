use super::{
    components::{
        ActionStyle, CriterionState, LessonStatus, StepState, action, card, criterion, feedback, footer, mode_card, progress, section_header, status,
        step,
    },
    tokens,
};
use egui_kittest::kittest::Queryable;

#[test]
fn actions_emit_only_when_enabled_and_support_keyboard() {
    let mut h = crate::test_harness::builder().build_ui_state(
        |ui, count: &mut usize| {
            tokens::scope(ui, |ui| {
                if action(ui, "Nộp bài", ActionStyle::Primary, true).clicked() {
                    *count += 1;
                }
                if action(ui, "Chưa mở khóa", ActionStyle::Secondary, false).clicked() {
                    *count += 100;
                }
            });
        },
        0,
    );
    h.get_by_label("Nộp bài").click();
    h.run();
    assert_eq!(*h.state(), 1);
    h.get_by_label("Chưa mở khóa").click();
    h.run();
    assert_eq!(*h.state(), 1);
    h.key_press(egui::Key::Tab);
    h.key_press(egui::Key::Space);
    h.run();
    assert_eq!(*h.state(), 2);
}

#[test]
fn scoped_styles_and_read_only_components() {
    let mut h = crate::test_harness::builder().build_ui(|ui| {
        let original = ui.style().clone();
        tokens::scope(ui, |ui| {
            for value in [LessonStatus::NotStarted, LessonStatus::InProgress, LessonStatus::Completed, LessonStatus::Locked] {
                status(ui, value);
            }
            for value in [CriterionState::Pending, CriterionState::Passed, CriterionState::Failed] {
                criterion(ui, "Tiêu chí", value);
            }
            progress(ui, 0, None);
            progress(ui, 10, Some(0));
            progress(ui, 50, Some(20));
            mode_card(ui, "Xem mẫu", "Quan sát máy thực hiện nhiệm vụ.", super::icons::Icon::Play, false, false);
            feedback(ui, "Chưa đúng", "Thử lại thao tác.", true);
            card(ui, |ui| {
                ui.label("Nội dung");
            });
        });
        assert_eq!(ui.style().as_ref(), original.as_ref());
    });
    h.run();
    assert!(h.query_by_label("Chưa kiểm tra").is_some());
    assert!(h.query_by_label("Đạt").is_some());
    assert!(h.query_by_label("Chưa đạt").is_some());
}

#[test]
fn official_logo_decodes() -> Result<(), image::ImageError> {
    let ctx = egui::Context::default();
    let texture = super::load_logo(&ctx)?;
    assert_eq!(texture.size(), [1448, 1086]);
    Ok(())
}

/// Component evidence, not screenshots of integrated learning screens.
#[test]
#[ignore = "Manual WGPU visual check: requires a working headless graphics adapter"]
fn gallery_renders_at_desktop_and_narrow_sizes() -> Result<(), Box<dyn std::error::Error>> {
    for (width, height) in [(1366.0, 768.0), (1600.0, 900.0), (1920.0, 1080.0), (360.0, 480.0)] {
        for scale in [1.0, 1.5] {
            let mut logo = None;
            let mut h = crate::test_harness::builder().with_size(egui::vec2(width, height)).with_pixels_per_point(scale).wgpu().build_ui(|ui| {
                tokens::scope(ui, |ui| {
                    ui.set_max_width(520.0_f32.min(ui.available_width()));
                    if logo.is_none() {
                        logo = super::load_logo(ui.ctx()).ok();
                    }
                    if let Some(texture) = &logo {
                        super::logo(ui, texture, 240.0_f32.min(ui.available_width()));
                    }
                    section_header(ui, "Thành phần UDA Quest", "Dữ liệu kiểm thử component");
                    ui.horizontal(|ui| {
                        for icon in [super::icons::Icon::Book, super::icons::Icon::Play, super::icons::Icon::Pointer, super::icons::Icon::Trophy] {
                            let (rect, _) = ui.allocate_exact_size(egui::vec2(tokens::ICON, tokens::ICON), egui::Sense::hover());
                            super::icons::paint(ui.painter(), rect, icon, tokens::PRIMARY);
                        }
                    });
                    footer(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            action(ui, "Nộp bài", ActionStyle::Primary, true);
                            action(ui, "Làm lại", ActionStyle::Secondary, true);
                            action(ui, "Gợi ý", ActionStyle::Ghost, false);
                        });
                    });
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        mode_card(ui, "Xem mẫu", "Quan sát máy thực hiện nhiệm vụ.", super::icons::Icon::Play, false, true);
                        mode_card(ui, "Làm theo", "Thực hành từng bước với hướng dẫn.", super::icons::Icon::Pointer, true, true);
                        mode_card(ui, "Thử thách", "Tự thực hiện và nhận điểm đánh giá.", super::icons::Icon::Trophy, false, false);
                        status(ui, LessonStatus::InProgress);
                        criterion(ui, "Tiêu chí chờ kiểm tra", CriterionState::Pending);
                        criterion(ui, "Tiêu chí đạt", CriterionState::Passed);
                        criterion(ui, "Tiêu chí chưa đạt", CriterionState::Failed);
                        for (i, state) in [StepState::Completed, StepState::Current, StepState::Pending].into_iter().enumerate() {
                            step(ui, i + 1, "Thao tác kiểm thử", "Mô tả bước có thể xuống dòng trong cửa sổ hẹp.", state);
                        }
                        feedback(ui, "Phản hồi", "Nội dung phản hồi từ bộ kiểm tra.", true);
                    });
                });
            });
            h.run();
            let rendered = h.render()?;
            let out = std::env::temp_dir().join("uda-quest-components");
            std::fs::create_dir_all(&out)?;
            rendered.save(out.join(format!("{width}x{height}-{scale}.png")))?;
        }
    }
    Ok(())
}
