# Quy định bổ sung — Visual Feedback Loop (ưu tiên cho nhiệm vụ UI UDA Quest)

- 11 ảnh trong docs/uda-quest/design là nguồn thiết kế chính thức.
- Với nhiệm vụ visual được chủ dự án giao, được phép chạy incremental Debug build, ứng dụng và screenshot harness; quy định này thay thế giới hạn cargo check-only bên dưới cho nhiệm vụ visual.
- Trước khi sửa UI: xác định viewport, DPI, font, vùng crop và trạng thái dữ liệu kiểm thử của từng mockup.
- Tạo scene driver chỉ dành cho debug/test; không đưa dữ liệu giả hoặc đường dẫn kiểm thử vào bản phát hành.
- Chạy tools/visual/compare.py với ảnh tham chiếu và ảnh thực tế cùng kích thước. Không resize để ép kết quả.
- Đọc diff/overlay, sửa component, chụp lại và lặp. SSIM >= 0.98 là mục tiêu hỗ trợ, không thay thế kiểm tra layout, clipping, font, icon và tương tác.
- Không cargo clean, không chạy build cạnh tranh, không build Release trong vòng lặp. Release chỉ sau nghiệm thu.
- Báo cáo riêng từng mockup: chưa chạy / fail / pass; lưu ảnh và kết quả thật. Không tự nhận đạt 100% khi thiếu screenshot.
- Nếu môi trường không chạy được ứng dụng, ghi rõ blocker và không giả lập kết quả nghiệm thu.

# AGENTS.md — UDA Quest

## 0. Quy trình phát triển tối giản — áp dụng hiện hành

- ChatGPT phụ trách phân tích, thiết kế, kiến trúc và đặc tả. Codex chỉ đóng vai trò lập trình viên, viết code đúng đặc tả được giao; không tự phân tích nghiệp vụ hoặc thay đổi thiết kế/kiến trúc.
- Người dùng trực tiếp build, chạy, kiểm thử và nghiệm thu. Các gate về chức năng/hình ảnh bên dưới do người dùng xác nhận, không tự đánh dấu đạt.
- Codex chỉ chạy `cargo check --locked -p <package bị ảnh hưởng>` để kiểm tra biên dịch. Không tự build Release, chạy test suite/layer harness, mở ứng dụng hoặc chụp ảnh UI.
- Không polling, không cargo clean, không chạy Cargo cạnh tranh. Tái sử dụng source và cache hiện có.
- BUILD.bat ở thư mục gốc dành cho người dùng: build Release có tiến trình, chỉ cập nhật TEST/UDAQuest.exe sau khi thành công; lỗi build/copy phải giữ EXE cũ. TEST.bat mở EXE này. Đường dẫn dựa trên vị trí script để di chuyển dự án được; cung cấp runtime cần thiết. Codex không chạy thử BUILD.bat hoặc TEST.bat.
- Chỉ đọc file liên quan trực tiếp; sửa nhỏ, dễ đọc, dễ bảo trì. Không tạo dependency, abstraction hoặc component dư thừa; tái sử dụng thành phần đang đúng.
- Không tạo tài liệu mới nếu chưa được yêu cầu. Cập nhật TASKS.md khi được giao; không tự lập kế hoạch hay chuyển sang nhiệm vụ tiếp theo.
- Báo cáo ngắn bằng tiếng Việt: phần đã triển khai, file thay đổi, kết quả cargo check và nội dung người dùng cần test. Tiết kiệm token tối đa.

Quy trình này thay thế các yêu cầu tự động build/kiểm thử/nghiệm thu trước đây. Các quy định kỹ thuật còn lại vẫn giữ nguyên.

## 1. Mission and scope

Build UDA Quest from scratch as a Vietnamese desktop learning extension for the clean upstream WordCraft (Rust/egui) editor. Preserve the upstream Word editor; do not reuse any previous OfficeQuest/UDA Quest implementation. The scope is Word only, not Excel or PowerPoint.

Work in the current repository. Inspect its actual layout before choosing paths. The reported baseline is WordCraft 0.21.0 at commit `7374341f4754ab27e21ed29d8810944c40e3990b`; verify rather than assume this is still HEAD.

## 2. Non-negotiable rules

- Preserve upstream editor behavior, licenses, attribution, dependency pins and existing tests.
- Do not import legacy Quest source, state, components or architecture.
- Do not delete upstream workspace packages merely because they are not desktop features; they may be dependencies or build tooling.
- No new dependencies without a concrete need and recorded justification.
- No blanket renames, global theme changes, destructive Git commands or unrelated refactors.
- Keep edits small and coherent; preserve existing user changes.
- No fake functionality, hardcoded completion, fabricated score/XP, or claims of tests not run.
- Read relevant code and existing AGENTS.md instructions before edits; avoid scanning generated target files.
- Use concise reports; prefer working code and evidence to lengthy documentation.

## 3. Product requirements

Brand: **UDA Quest**. Slogan: **Học thực chất, làm cực chất.** Vietnamese learner-facing labels.

Integrate one UDA Quest tab into the existing editor ribbon. It contains brand identity, Danh sách bài, Xem mẫu, Làm theo, Thử thách, and real level/XP progress.

Quest content stays in a right-side panel, approximately one third of the available window width at normal desktop sizes. Keep the Word editor usable. Do not open separate pages or windows for learning modes.

Seven screen states: empty panel, lesson catalogue, lesson detail, demo, guided practice, challenge, results. Support back/navigation, panel collapse/reopen, responsive width, scrolling content, and accessible action footer. Maintain consistent UI across all lessons.

Learning modes:
- Xem mẫu: demonstrate actual editor operations step by step, with playback/pause/replay and a separate demo document. Clean up overlays and simulated cursor on completion or cancellation. No XP for viewing.
- Làm theo: present one actionable step at a time, validate actual document state, provide useful feedback, and support retry.
- Thử thách: independent task, validate final document against defined criteria; no pretend implementation.
- Results: show evidence-based criteria, earned score/XP and feedback. Define scoring before implementation.
- Progress: unlock lessons using explicit prerequisites; persist verified achievements and avoid duplicate XP. Catalogue may contain clearly marked unavailable previews.

Target: 20 lessons eventually; implement one complete WORD-001 vertical slice first. Exact lesson objectives, criteria, reward rules and subsequent lesson content must be specified before implementation; do not invent approved requirements.

## 4. Design authority

The clean repository may not contain design images. Their absence is expected, not a Phase 00 blocker. Do not search for the old project or invent replacements.

When supplied by the owner, store these six reference images under `docs/design/` (actual filenames/extensions may vary):
1. Official logo
2. Design System
3. Ribbon
4. Quest Panel
5. Lesson catalogue
6. Lesson detail

Use them as the mandatory visual source of truth. Do not assume a mockup's example scores, XP or lesson counts are real data. Use the official logo asset when supplied and authorized; do not substitute emoji or a new logo. Avoid extracting proprietary assets from mockups. Until references are supplied, do not implement final branded UI or claim visual approval.

Provisional design tokens from the agreed direction, subject to verification against supplied references: primary green #008B3E; accent orange #F17F50; white #FFFFFF; surface #F7F8FA; soft green #E8F5ED; soft orange #FFF1E9; primary text #182B24; muted #667085; border #E5E7EB. Segoe UI if available, with supported fallback; no proprietary font bundling. Use semantic tokens, shared spacing, typography, icon and interaction states. Scope styles to Quest, not the whole editor.

## 5. Architecture

Follow the assigned architecture and inspected upstream extension points. Keep logical boundaries without creating unnecessary crates or abstract frameworks.

- Domain: lesson definitions, prerequisites, validation contracts, scoring and progression rules. No egui or filesystem dependencies.
- Application/controller: single owner of Quest transitions and use cases; typed routes and modes; distinguish selected lesson from active attempt.
- WordCraft adapter: minimal bridge to actual editor commands and document inspection. Reuse editor operations rather than duplicate them. Do not assume a plugin or post-command observer API exists.
- Persistence: versioned progress schema, safe writes, error handling; no scoring logic in storage.
- UI: render read-only view data and emit intents; shared Quest components and tokens. No direct grading, disk writes or independent XP counters.

Editor Session remains authoritative for document edits and undo. Separate free-editing, practice and demo document identity and state. No implicit replacement or loss of user documents. Validate actual current state; undo can invalidate current task criteria without arbitrarily erasing previously earned achievements. Keep demo operations bounded and cancelable.

## 6. Development phases and gates

Execute only the tasks explicitly assigned by the user. Do not jump ahead or implement features while required decisions are unresolved. Phase gates below describe owner acceptance, not authorization for Codex to run builds or tests.

| Phase | Deliverable | Exit gate |
| --- | --- | --- |
| 00 | Clean upstream baseline | Desktop build and launch evidence; record commit, environment and extension seams |
| 01 | Requirements and architecture | Approved scope, module boundaries, typed state model, lesson/validation contract, scoring rules and test plan |
| 02 | Design system | Six supplied references inspected; official assets ready; shared tokens/components reviewed |
| 03 | Ribbon and empty panel | Real desktop screenshots match reference hierarchy; responsive navigation |
| 04 | Catalogue and lesson detail | Real metadata, correct locked/available states, three mode entry points; unavailable features disabled |
| 05 | WORD-001 vertical slice | Demo, guided practice and challenge work against real document state; results and persistence verified |
| 06 | Hardening | Undo, cancellation, restart, document isolation, failure paths, visual regression and normal editor checks |
| 07 | Lesson expansion | Remaining lessons implemented individually against approved criteria and tested |
| 08 | Windows distribution | Release build, packaging and clean Windows machine smoke test; no Rust/VS Code required for users |

Phase 00 can finish without design images. Phase 02 cannot claim design acceptance without them. Do not launch competing Cargo commands. Reuse cache; never cargo clean.

## 7. Baseline and verification

Codex chỉ kiểm tra package thực sự bị ảnh hưởng từ workspace root:

```powershell
cargo check --locked -p wordcraft-ui-egui
```

Không chạy thêm build, test suite, layer check, app launch hoặc screenshot harness. Không đổi lockfile/pins để né lỗi. Ghi kết quả cargo check thực tế; nếu chưa xong thì báo chưa có kết quả, không polling.

Người dùng build/chạy và kiểm thử UI: 1366x768, 1600x900, 1920x1080, cửa sổ hẹp/thấp, Windows 100%/150%; wrapping, clipping, cuộn, focus, disabled, footer và vùng soạn thảo. Codex chỉ nêu các mục cần test, không chụp ảnh hoặc tự nghiệm thu từ cargo check.

Người dùng kiểm thử chức năng theo phạm vi được giao: thành công/thất bại, undo, replay/cancel, khóa bài, thưởng trùng, restart, lỗi lưu và chỉnh sửa/lưu/mở lại Word. Giữ nguyên test upstream; không tự chạy test suite.

## 8. Documentation and workflow

Keep upstream documentation intact. Windows filenames are case-insensitive; do not overwrite existing architecture.md or roadmap.md with uppercase variants. Put new project-specific docs under `docs/uda-quest/`:
- REQUIREMENTS.md
- ARCHITECTURE.md
- DESIGN_SPEC.md
- ROADMAP.md
- TASKS.md
- TEST_PLAN.md

Reuse or migrate any already-created UDA Quest planning sections without duplicating conflicting specifications. Track phase/task status, acceptance criteria, decisions and blockers in TASKS.md. Record only verified results.

For every task:
1. Read only directly relevant code, instructions and the assigned specification.
2. Implement the assigned changes, reusing working code; do not add planning documents or change architecture.
3. Run only cargo check for affected packages.
4. Update the requested task status; report changed files, compilation results and checks the user must perform. Stop at the assigned scope.

Stop at the phase gate. Never mark a blocked or untested requirement as complete. Ask only for essential missing owner decisions; continue independent work when possible.

## 9. Definition of done

A phase is done only when its acceptance criteria are evidenced. Final product is done only when Word editing remains functional, approved UI is visually verified, learning modes and progression use real data, supported lessons pass tests, and a normal Windows user can install/open the packaged application without development tools.
