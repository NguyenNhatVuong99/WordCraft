# UDA Quest task status

Kế hoạch hiện hành: [MASTER_PLAN.md](MASTER_PLAN.md), được chủ sở hữu duyệt ngày 2026-12-13.
Phạm vi thực thi hiện hành: **P3.04–P3.05** theo yêu cầu mới của chủ sở hữu.
Tái sử dụng P3.01–P3.03; P3.06 trở đi chưa triển khai. Quy trình tối giản trong AGENTS.md áp dụng từ lượt này:
Codex viết code và chỉ cargo check package liên quan; người dùng build/chạy/kiểm thử/nghiệm thu.

## Trạng thái kế hoạch tổng thể

| Giai đoạn | Trạng thái thực tế |
| --- | --- |
| 1. Khởi tạo và phân tích | Đã có baseline/seams/kiến trúc; chưa đủ bằng chứng đóng toàn bộ gate cũ. |
| 2. Thiết kế UI/UX | Đã phân tích 11 ảnh và có DESIGN_SPEC; chưa nghiệm thu hình ảnh thực tế. |
| 3. Hiện thực hóa giao diện | Đã có nền tảng P3.01–P3.03; đang triển khai P3.04–P3.05, chờ người dùng kiểm thử/nghiệm thu; P3.06–P3.12 chưa triển khai. |
| 4. Phát triển và tích hợp nghiệp vụ | Có code nền tảng từ trước; chưa tích hợp, còn thiếu quyết định bài mẫu và scoring. |
| 5. Hoàn thiện một module bài tập mẫu | Chưa triển khai. |
| 6. Nhân rộng module cho 3 buổi Word | Chưa triển khai; phụ thuộc nghiệm thu bài mẫu và nội dung được duyệt. |
| 7. Kiểm thử và đóng gói | Chưa triển khai nghiệm thu/phân phối; các test cục bộ được ghi riêng bên dưới. |

## Phase 01 - requirements and architecture

Status: in progress

- [x] Verified baseline commit `7374341f4754ab27e21ed29d8810944c40e3990b`
- [x] Verified Rust 1.99.1 and Cargo 1.99.1
- [x] Identified `Session::run`, body text, engine document identity/revision and the egui ribbon seam
- [x] Defined crate/module boundaries
- [ ] Run targeted crate tests
- [x] Run workspace layering gate — verified 2026-12-13: 20 crates, no violations
- [ ] Record final verification and blockers

Current blocker: WORD-001 objective, criteria, pass/perfect scoring and reward XP have not been approved.
No lesson content was implemented in Phase 01.

## Giai đoạn 3 — giới hạn P3.01–P3.03 (2026-12-13)

Chủ sở hữu đã duyệt cách chia P3.01–P3.03; MASTER_PLAN.md đã được tạo theo kế hoạch 7 giai đoạn.
Giữ các ghi chép Phase 01 phía trên để truy vết; không tự đóng các gate còn thiếu.

| Mục | Trạng thái | Bằng chứng / tiêu chí còn lại |
| --- | --- | --- |
| P3.01 — phân tích thiết kế, đặc tả, logo | Xong phần đặc tả và asset | Xem trực tiếp đủ 11 PNG; DESIGN_SPEC.md; loader + vùng UV logo chính thức, giữ tỷ lệ; test decode đạt. Chưa duyệt hiển thị. |
| P3.02 — token tập trung | Xong code và test isolation | `ui-egui/src/uda_quest/tokens.rs`; màu/cỡ chữ/spacing/radius; style chỉ trong child UI; test không làm đổi style cha đạt. |
| P3.03 — shared components | Code và test chức năng đạt; chưa hoàn tất gate hình ảnh | Action, card, tag, progress, criterion, feedback, mode card, step, header, footer, score và outline icons; không chứa nghiệp vụ. Cần kiểm chứng render. |
| P3.04 — Ribbon | Đã viết code; cargo check đạt; chờ người dùng kiểm thử/nghiệm thu | Một tab trong Ribbon hiện hữu; logo/slogan chính thức, bốn nút, Level/XP chưa khởi tạo; các mode disabled khi chưa có bài. |
| P3.05 — Quest Panel | Đã viết code; cargo check đạt; chờ người dùng kiểm thử/nghiệm thu | Panel phải 1/3 vùng editor, empty state, thu gọn/mở lại, cuộn và footer riêng; không sửa tài liệu. |
| P3.06 — Danh sách và chi tiết bài | Chưa triển khai | Metadata 3 buổi phải được duyệt; không lấy số chương/bài từ ảnh. |
| P3.07 — Xem mẫu | Chưa triển khai | UI phát intent; chức năng chưa hỗ trợ phải disabled. |
| P3.08 — Làm theo | Chưa triển khai | UI chỉ hiển thị bước và kết quả validation do controller cung cấp. |
| P3.09 — Thử thách | Chưa triển khai | Yêu cầu độc lập, retry/submit; không giả lập kết quả. |
| P3.10 — Kết quả và phản hồi | Chưa triển khai | Hai trạng thái đạt/chưa đạt, bằng chứng và phần thưởng thật. |
| P3.11 — Hồ sơ và thành tích | Chưa triển khai; thiếu mockup riêng | Không chặn P3.01–P3.03; chưa tự tạo thiết kế thay thế. |
| P3.12 — Nghiệm thu giao diện | Chưa triển khai | Ma trận ảnh/kích thước/scaling và editor usability theo MASTER_PLAN. |

Tái sử dụng egui Button/Frame/ProgressBar/ScrollArea, image decoder và test harness đã có;
không thêm dependency, không sửa domain/controller, không dùng source legacy.
Giữ nguyên các thay đổi có sẵn trong AGENTS.md, Cargo.lock, docs/architecture.md,
xtask/src/layers.rs và crate uda-quest. HEAD vẫn là `7374341f4754ab27e21ed29d8810944c40e3990b`.

Quyết định theo yêu cầu mới: Word có 3 module chính/3 buổi; từng bài tập độc lập,
dùng chung UI/engine; chỉ một bài mẫu. Không lấy 4 chương, điểm/XP hay bài tập trong mockup làm dữ liệu được duyệt.
Thiếu mockup hồ sơ không cản phạm vi này.

### Kết quả kiểm chứng

Cập nhật theo xác nhận phạm vi của chủ sở hữu ngày 2026-12-13: đã rà soát và giữ nguyên code Rust
đang hoạt động trong `ui-egui/src/uda_quest/`, tạo MASTER_PLAN, cập nhật TASKS và liên kết DESIGN_SPEC.
Không tạo lại component, không sửa Core hay thêm dependency. Chạy lại lệnh test Release có override
package UI bên dưới bằng cache: **3 passed, 0 failed, 1 ignored**, 1355 filtered out;
Cargo hoàn tất trong 3.62s, test 0.05s. Gallery GPU không được chạy lại vì chưa có thay đổi code/render
hay bằng chứng môi trường GPU đã được khắc phục; giới hạn hình ảnh trước đó vẫn còn hiệu lực.

- `rustfmt --check --edition 2024` trên năm file Quest: đạt.
- `git diff --check`: đạt; Git chỉ cảnh báo LF/CRLF ở file đã sửa từ trước.
- `cargo run --release --locked -p xtask -- layers`: đạt, 20 crate, không vi phạm.
- Build test dùng `cargo test --release --locked -p wordcraft-ui-egui --lib uda_quest --config 'profile.release.package.wordcraft-ui-egui.opt-level=0' --no-default-features -- --nocapture`: biên dịch đạt. Override chỉ trong lệnh để giữ Release dependency cache và giảm thời gian tối ưu toàn bộ test UI; không đổi cấu hình repository.
- Chạy binary đã build với `uda_quest --skip gallery_renders_at_desktop_and_narrow_sizes`: **3 passed, 0 failed**, 1356 filtered out. Kiểm tra decode logo, click/disabled/keyboard, trạng thái tiêu chí và style isolation.
- Lần kiểm tra cuối sau khi đánh dấu gallery chạy thủ công: `cargo test --release --locked -p wordcraft-ui-egui --lib uda_quest --config 'profile.release.package.wordcraft-ui-egui.opt-level=0' --no-default-features` đạt: **3 passed, 0 failed, 1 ignored**, 1355 filtered out; build 5m45s, test 0.07s. Không phải toàn bộ test WordCraft.
- Lỗi harness trần thiếu glyph tiếng Việt đã sửa bằng harness font/runtime có sẵn của WordCraft; ba test trên đạt sau sửa.
- Lệnh Release opt-level=3 đầu tiên được chủ động dừng khi tối ưu test UI quá lâu; không tính là test đạt hay lỗi code.
- Gallery WGPU: chưa tạo được ảnh đầu tiên với backend mặc định hoặc `WGPU_BACKEND=vulkan`; đã chủ động dừng hai tiến trình render không hoàn tất. **Chưa có screenshot, chưa nghiệm thu hình ảnh**. Test gallery chuyển sang `ignore` để chạy thủ công với `--ignored` trên máy có headless adapter hoạt động; không làm bộ test thường phụ thuộc GPU.

Chưa kiểm chứng tương tác hover/pressed bằng pixel, Segoe UI thực tế, clipping/scroll/focus visual và editor tại Windows 100%/150%. Test gallery có ma trận 1366×768, 1600×900, 1920×1080, 360×480 ở 1×/1,5×, nhưng chưa đạt kiểm chứng render.
Không cargo clean, không chạy Cargo song song, không thay dependency pins, không thêm dependency.
Chưa tích hợp ribbon/panel, chưa triển khai bài tập hoặc chuyển sang mục tiếp theo.

## P3.04–P3.05 — lượt triển khai hiện hành

- AGENTS.md: thay quy trình tự build/test/screenshot bằng quy trình tối giản của chủ sở hữu; giữ các ràng buộc kỹ thuật.
- Tích hợp tại `ribbon.rs`, `app/frame.rs`, `chrome.rs`; phần hiển thị nằm trong `uda_quest/integration.rs`, được khai báo ở `uda_quest/mod.rs`.
- State panel/texture thuộc ChromeOpen nên được giữ riêng theo cửa sổ bằng cơ chế WindowUi hiện hữu. Không thay Session, Core, document/undo, dependencies hay pins.
- Tab mở panel; nút Danh sách bài trên Ribbon mở lại empty panel. Ba mode học disabled; CTA danh sách ở footer cũng disabled và có giải thích vì P3.06 chưa triển khai.
- Chưa nối progress application: hiển thị “Chưa khởi tạo”, thanh không có phần trăm; không lấy XP/level ví dụ từ mockup. View nhận dữ liệu thật khi được nối ở phạm vi sau.
- Chỉ chạy `cargo check --locked -p wordcraft-ui-egui`: **đạt**, exit code 0, 4m53s; có cảnh báo unused patch của dependency graph, không đổi pins/lockfile. Không build Release, test suite, mở app hoặc chụp ảnh.
- Người dùng cần test: tab gốc/contextual tabs; logo/slogan; hover/active/disabled/focus; mở tab, thu gọn/mở lại bằng cạnh phải và Ribbon; đổi tab; resize/hẹp/thấp; cuộn và footer; Windows 100%/150%; chỉnh sửa/undo/lưu/mở Word và cửa sổ phụ.
- **Chưa nghiệm thu UI/chức năng chạy thực tế.** P3.06 trở đi không triển khai. Các kết quả test/harness phía trên là lịch sử của lượt trước, không phải kiểm thử theo quy trình hiện hành.
