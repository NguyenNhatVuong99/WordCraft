//! Headless UI screenshots: renders the whole WordCraft window offscreen (wgpu), so it works
//! with a locked screen or a hidden window.
//!
//! `cargo run -p wordcraft-ui-egui --example ui_shot -- script.jsonl`
//!
//! The script is JSON lines: control-channel requests (`{"method": …, "params": …}`, see
//! `docs/control-protocol.md`), `{"shot": "/abs/out.png"}` to save the window as PNG, or
//! `{"steps": n}` to run extra frames, or `{"wait": ms}` to keep running frames for a while (for
//! background work such as a Zotero session). The window is 1440×900 pt at 2× and opens the sample
//! document unless the first line is `{"empty": true}`; `{"empty": true, "startScreen": true}`
//! starts the way the desktop app does with nothing to open (File › Home, #766). A line
//! `{"width": w}`, `{"height": h}` or `{"ppp": s}` sets the window size in points or its pixels
//! per point (e.g. 1.45 for a 145 % desktop, to see text as it is drawn there).
//! `{"demoPacks": true}` lists a few sample Language packs (installs only record themselves), and
//! (with `{"network": true}` on a line, downloading is already on) `{"demoPacks": "store"}` uses a real font store, as the desktop app does, in a new temporary
//! folder rather than the person's, or in `"storeDir"` given on the same line (with
//! `CRAFT_LANGUAGE_PACK_INDEX` for a local pack index).

use craft::automation::control::{ControlChannel, ControlRequest};
use wordcraft_engine::Session;
use wordcraft_ui_egui::{Services, WordApp};

static READY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn main() {
    let path = std::env::args().nth(1).expect("usage: ui_shot script.jsonl");
    let script = std::fs::read_to_string(&path).expect("read script");
    let (tx, rx) = std::sync::mpsc::channel::<ControlRequest>();
    let lines: Vec<serde_json::Value> =
        script.lines().filter(|l| !l.trim().is_empty()).map(|l| serde_json::from_str(l).expect("json line")).collect();
    #[cfg(debug_assertions)]
    let quest_scene = lines.iter().find_map(|l| l.get("udaQuestScene").and_then(|v| v.as_u64()));
    #[cfg(debug_assertions)]
    if let Some(scene @ (1 | 2)) = quest_scene {
        quest_component_scene(scene, &lines);
        return;
    }
    #[cfg(not(debug_assertions))]
    let quest_scene: Option<u64> = {
        assert!(!lines.iter().any(|l| l.get("udaQuestScene").is_some()), "UDA Quest scenes require a Debug build");
        None
    };
    let doc = if quest_scene.is_some_and(|n| n >= 6) {
        quest_fixture_document()
    } else if quest_scene.is_some() || lines.first().is_some_and(|l| l.get("empty").is_some()) {
        wordcraft_doc::Document::new()
    } else {
        wordcraft_engine::sample::sample_document()
    };
    match lines.iter().find_map(|l| l.get("demoPacks")) {
        Some(serde_json::Value::String(s)) if s == "store" => {
            // `"storeDir"` on the same line names the folder (to show packs put there beforehand).
            let dir = lines
                .iter()
                .find_map(|l| l.get("storeDir").and_then(|v| v.as_str()))
                .map(std::path::PathBuf::from)
                .unwrap_or_else(|| std::env::temp_dir().join(format!("ui_shot-font-store-{}", std::process::id())));
            wordcraft_engine::packs::use_font_store_in(dir, true);
        }
        Some(_) => {
            // `"network": true` on a line has downloading already on (to show what follows a click on Add a language…).
            let backend = wordcraft_engine::packs::FixedBackend::sample();
            if lines.iter().any(|l| l.get("network") == Some(&serde_json::Value::Bool(true))) {
                backend.network.store(true, std::sync::atomic::Ordering::Relaxed);
            }
            wordcraft_engine::packs::set_backend(Some(std::sync::Arc::new(backend)));
        }
        None => {}
    }
    let mut app = WordApp::new(Session::new(doc), Services::default()).with_control(ControlChannel::new(rx));
    #[cfg(debug_assertions)]
    if let Some(scene) = quest_scene {
        assert!((3..=11).contains(&scene) && app.uda_quest_visual_scene(scene as u8), "invalid UDA Quest scene");
        if scene >= 7 {
            let result = app.session.run("select.range", &serde_json::json!({
                "anchor": wordcraft_doc::Pos::body(0, 0),
                "focus": wordcraft_doc::Pos::body(0, "BÁO CÁO THỰC TẬP".len())
            }));
            assert!(result.is_ok(), "select fixture title");
        }
    }
    if lines.first().is_some_and(|l| l.get("startScreen").is_some()) {
        app.start_screen();
    }
    let w = lines.iter().find_map(|l| l.get("width").and_then(|v| v.as_f64())).unwrap_or(1440.0) as f32;
    let h = lines.iter().find_map(|l| l.get("height").and_then(|v| v.as_f64())).unwrap_or(900.0) as f32;
    let ppp = lines.iter().find_map(|l| l.get("ppp").and_then(|v| v.as_f64())).map(|p| p.clamp(0.5, 4.0)).unwrap_or(2.0) as f32;
    let mut harness =
        egui_kittest::Harness::builder().with_size(egui::vec2(w, h)).with_pixels_per_point(ppp).with_max_steps(1_000_000).wgpu().build_ui_state(
            |ui, app: &mut WordApp| {
                if !READY.load(std::sync::atomic::Ordering::Relaxed) {
                    return;
                }
                let ctx = ui.ctx().clone();
                app.logic(&ctx);
                app.ui(ui);
            },
            app,
        );
    harness.input_mut().max_texture_side = Some(8192);
    // PLAN(app-hub): craft-ui `testing` feature and craft-automation in dev-dependencies
    // PLAN(shell-w11): assumed `wordcraft_ui_egui::ui_fonts` and `i18n::Lang::EN`
    if let Err(error) = craft::ui::shell::embed::install(
        &harness.ctx,
        craft::ui::testing::install_spec(),
        &wordcraft_ui_egui::ui_fonts(wordcraft_ui_egui::i18n::Lang::EN),
    ) {
        eprintln!("installing the UI runtime failed: {error:?}");
        std::process::exit(1);
    }
    READY.store(true, std::sync::atomic::Ordering::Relaxed);
    step_n(&mut harness, 6);
    for l in lines {
        if let Some(p) = l.get("shot").and_then(|v| v.as_str()) {
            step_n(&mut harness, 4);
            match harness.render() {
                Ok(img) => {
                    img.save(p).expect("save png");
                    println!("{p}");
                }
                Err(e) => eprintln!("render failed: {e}"),
            }
        } else if let Some(n) = l.get("steps").and_then(|v| v.as_u64()) {
            step_n(&mut harness, n as usize);
        } else if let Some(ms) = l.get("wait").and_then(|v| v.as_u64()) {
            let end = std::time::Instant::now() + std::time::Duration::from_millis(ms);
            while std::time::Instant::now() < end {
                step(&mut harness);
                std::thread::sleep(std::time::Duration::from_millis(16));
            }
        } else if let Some(m) = l.get("method").and_then(|v| v.as_str()) {
            let (req, reply) = ControlRequest::new(m, l.get("params").cloned().unwrap_or_default());
            tx.send(req).expect("send");
            for _ in 0..60 {
                step(&mut harness);
                if let Ok(r) = reply.try_recv() {
                    let s = r.to_string();
                    // `UI_SHOT_FULL=1` prints whole replies (e.g. `document.inspect` for scripted checks).
                    let cut = if std::env::var_os("UI_SHOT_FULL").is_some() { s.len() } else { s.len().min(300) };
                    println!("{m}: {}", s.get(..cut).unwrap_or(&s));
                    break;
                }
            }
            step_n(&mut harness, 2);
        }
    }
}

/// Hands the app's frame input to the runtime and advances one UI frame.
fn step(harness: &mut egui_kittest::Harness<'_, WordApp>) {
    let ctx = harness.ctx.clone();
    craft::ui::shell::embed::before_input(&ctx, |out| harness.state_mut().frame_input(out));
    harness.step();
}

fn step_n(harness: &mut egui_kittest::Harness<'_, WordApp>, n: usize) {
    for _ in 0..n {
        step(harness);
    }
}

#[cfg(debug_assertions)]
fn quest_component_scene(scene: u64, lines: &[serde_json::Value]) {
    use wordcraft_ui_egui::uda_quest::{self as quest, components as c, icons, tokens as t};
    let size = if scene == 1 { egui::vec2(1040.0, 265.0) } else { egui::vec2(1536.0, 1024.0) };
    let mut logo = None;
    let mut harness = egui_kittest::Harness::builder().with_size(size).with_pixels_per_point(1.0).wgpu().build_ui(move |ui| {
        if !READY.load(std::sync::atomic::Ordering::Relaxed) { return; }
        if logo.is_none() { logo = Some(quest::load_logo(ui.ctx()).expect("official logo")); }
        if scene == 1 {
            // Render the actual loaded asset at its native pixel size; no resampling.
            if let Some(texture) = &logo {
                let painter = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("quest-logo-fixture")));
                painter.image(texture.id(), egui::Rect::from_min_size(egui::Pos2::ZERO, size), egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)), egui::Color32::WHITE);
            }
            return;
        }
        // Design board: actual reusable components, not a reproduction of the design sheet.
        t::scope(ui, |ui| {
            if let Some(texture) = &logo { quest::logo(ui, texture, 240.0); }
            ui.heading("UDA Quest — Design system component evidence");
            ui.columns(3, |cols| {
                let ui = &mut cols[0];
                for (name, color) in [("Primary", t::primary()), ("Accent", t::accent()), ("Surface", t::surface()), ("Soft green", t::soft_green()), ("Soft orange", t::soft_orange()), ("Text", t::text()), ("Muted", t::muted()), ("Border", t::border())] {
                    ui.horizontal(|ui| {
                        let (rect, _) = ui.allocate_exact_size(egui::vec2(80.0, 32.0), egui::Sense::hover());
                        ui.painter().rect_filled(rect, t::RADIUS, color);
                        ui.label(name);
                    });
                }
                let ui = &mut cols[1];
                for (label, height) in [("Tiêu đề panel", t::panel_title()), ("Tiêu đề bài học", t::lesson_title()), ("Tiêu đề nhóm", t::group_title()), ("Nội dung", t::body()), ("Chú thích", t::supporting())] {
                    ui.label(egui::RichText::new(label).size(height));
                }
                ui.horizontal(|ui| {
                    for icon in [icons::Icon::Book, icons::Icon::Play, icons::Icon::Pointer, icons::Icon::Trophy] {
                        let (rect, _) = ui.allocate_exact_size(egui::Vec2::splat(t::icon()), egui::Sense::hover());
                        icons::paint(ui.painter(), rect, icon, t::primary());
                    }
                });
                for (text, style, enabled) in [("Nộp bài", c::ActionStyle::Primary, true), ("Làm lại", c::ActionStyle::Secondary, true), ("Kiểm tra", c::ActionStyle::Confirm, true), ("Chưa mở khóa", c::ActionStyle::Ghost, false)] {
                    c::action(ui, text, style, enabled);
                }
                c::progress(ui, 200, Some(500));
                let ui = &mut cols[2];
                for (title, icon, guided) in [("Xem mẫu", icons::Icon::Play, false), ("Làm theo", icons::Icon::Pointer, true), ("Thử thách", icons::Icon::Trophy, false)] {
                    c::mode_card(ui, title, "Nội dung thực hành", icon, guided, true);
                }
                for status in [c::LessonStatus::NotStarted, c::LessonStatus::InProgress, c::LessonStatus::Completed, c::LessonStatus::Locked] { c::status(ui, status); }
                for (i, state) in [c::StepState::Completed, c::StepState::Current, c::StepState::Pending].into_iter().enumerate() { c::step(ui, i + 1, "Thao tác", "Mô tả bước", state); }
                c::criterion(ui, "Tiêu chí đánh giá", c::CriterionState::Passed);
                c::feedback(ui, "Phản hồi", "Thử lại thao tác.", true);
            });
        });
    });
    craft::ui::shell::embed::install(&harness.ctx, craft::ui::testing::install_spec(), &wordcraft_ui_egui::ui_fonts(wordcraft_ui_egui::i18n::Lang::EN)).expect("install UI runtime");
    READY.store(true, std::sync::atomic::Ordering::Relaxed);
    for _ in 0..6 { harness.step(); }
    let shot = lines.iter().find_map(|l| l.get("shot").and_then(|v| v.as_str())).expect("component shot path");
    harness.render().expect("component render").save(shot).expect("save component screenshot");
    println!("{shot}");
}

// Use only a disposable document; never open or change the learner's own file.
fn quest_fixture_document() -> wordcraft_doc::Document {
    use wordcraft_doc::{Document, Paragraph, para_block, props::{Align, CharProps}};
    let mut doc = Document::new();
    let mut title = Paragraph::with_text("BÁO CÁO THỰC TẬP", CharProps {
        font: Some("Times New Roman".into()), size: Some(18.0), bold: Some(true), ..Default::default()
    });
    title.props.align = Some(Align::Center);
    let body = CharProps { font: Some("Times New Roman".into()), size: Some(12.0), ..Default::default() };
    doc.body = vec![
        para_block(title),
        para_block(Paragraph::with_text("Sinh viên: Nguyễn Văn An", body.clone())),
        para_block(Paragraph::with_text("Lớp: IT2308 – Khoa Công nghệ thông tin", body.clone())),
        para_block(Paragraph::with_text("Báo cáo này trình bày quá trình thực tập tại doanh nghiệp, các công việc được giao, kết quả đạt được và những bài học kinh nghiệm.", body)),
    ];
    doc
}
