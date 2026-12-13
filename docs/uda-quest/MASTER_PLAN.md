# UDA Quest — kế hoạch tổng thể

Kế hoạch 7 giai đoạn và mã P3.01–P3.12 được chủ sở hữu duyệt ngày 2026-12-13.
Trạng thái và bằng chứng thực thi nằm trong [TASKS.md](TASKS.md); đặc tả hình ảnh nằm trong [DESIGN_SPEC.md](DESIGN_SPEC.md).
Phạm vi hiện được phép thực hiện: **P3.01–P3.03**, chưa tích hợp Ribbon hoặc Panel vào editor.

## Phạm vi và nguyên tắc

- Word trên desktop WordCraft Rust/egui; giữ nguyên Core, theme toàn cục, giấy phép, pins và test upstream.
- Word có **3 module chính tương ứng 3 buổi học**. Mỗi bài tập là module độc lập dùng chung UI và engine.
- Hoàn thiện **một module bài tập mẫu** trước khi nhân rộng. Nội dung ba buổi, số bài và tiêu chí từng bài cần được duyệt trước triển khai nghiệp vụ.
- Dùng 11 ảnh chính thức trong `design/`; logo từ asset được cung cấp. Điểm/XP, level và số chương/bài trong ảnh chỉ là ví dụ.
- UI nhận view data và phát intent; controller quản lý chuyển trạng thái; domain quyết định validation/scoring/progression; adapter dùng lệnh và trạng thái Session thật; storage chỉ lưu thành tích đã xác minh.
- Tái sử dụng code đúng, kiểm thử phần thay đổi, tận dụng Release cache; không cargo clean, không build Cargo cạnh tranh.

## Bảy giai đoạn

| Giai đoạn | Đầu ra | Điều kiện nghiệm thu |
| --- | --- | --- |
| 1. Khởi tạo và phân tích | Baseline upstream, môi trường, extension seams, yêu cầu và ranh giới kiến trúc | Có bằng chứng build/launch desktop; ghi nhận thay đổi có sẵn; kiến trúc và quyết định còn thiếu được theo dõi. |
| 2. Thiết kế UI/UX | Phân tích ảnh chính thức, luồng màn hình, asset và đặc tả dùng chung | Đối chiếu từng ảnh; phân biệt dữ liệu ví dụ với nghiệp vụ; chỉ ghi duyệt hình ảnh khi có bằng chứng. Thiếu ảnh hồ sơ không chặn P3.01–P3.03. |
| 3. Hiện thực hóa giao diện | P3.01–P3.12 bên dưới | Component và màn hình dùng chung, tiếng Việt, responsive, accessible; có test và ảnh thật tương ứng phạm vi được giao. |
| 4. Phát triển và tích hợp nghiệp vụ | Controller, adapter WordCraft, validation, scoring, prerequisites và persistence nối với UI | Hợp đồng bài mẫu, tiêu chí đạt/điểm/XP/level được duyệt trước; kiểm tra tài liệu thật, cách ly tài liệu, không thưởng trùng, lưu an toàn và xử lý lỗi. |
| 5. Hoàn thiện một module bài tập mẫu | Một bài hoàn chỉnh qua Xem mẫu, Làm theo, Thử thách và Kết quả | Kiểm chứng thành công/thất bại, undo, retry, pause/replay/cancel, restart, cách ly tài liệu, lỗi lưu và chống nhận XP lặp; Word chỉnh sửa/lưu/mở lại bình thường. |
| 6. Nhân rộng module cho 3 buổi Word | Các bài độc lập theo nội dung ba buổi đã duyệt | Từng bài có mục tiêu, tài liệu, tiêu chí, prerequisites, phần thưởng và test riêng; dùng chung UI/engine; không tạo hàng loạt từ nội dung chưa duyệt. |
| 7. Kiểm thử và đóng gói | Regression, Release build, bộ cài và hướng dẫn sử dụng | Nghiệm thu hình ảnh/chức năng; smoke test trên Windows sạch, người dùng mở được ứng dụng không cần Rust hoặc VS Code. |

## Nhiệm vụ giai đoạn 3

| Mã | Nhiệm vụ | Đầu ra và tiêu chí nghiệm thu |
| --- | --- | --- |
| P3.01 | Phân tích mockup, chuẩn hóa đặc tả giao diện và tích hợp logo | Đối chiếu đủ 11 ảnh trong DESIGN_SPEC; loader/component dùng logo chính thức đúng tỷ lệ; báo lỗi decode; không vẽ logo thay thế. |
| P3.02 | Design Token tập trung | Màu, typography, spacing, radius, icon và trạng thái tương tác dùng chung; style chỉ trong Quest; test không làm đổi style UI cha; ghi rõ font fallback. |
| P3.03 | Shared Components và kiểm thử | Tái sử dụng action/card/status/progress/criterion/feedback/mode/step/header/footer/score/icon hiện có; dữ liệu do caller cung cấp, không grading/ghi disk; test click, disabled, bàn phím, trạng thái và style isolation; kiểm chứng render riêng, không nhận compile làm nghiệm thu hình ảnh. |
| P3.04 | Ribbon | Một tab UDA Quest; logo, bốn mục điều hướng và tiến độ nhận từ view data; active/hover/disabled/focus đúng đặc tả; không đổi ribbon/theme upstream ngoài seam được phép. |
| P3.05 | Quest Panel | Panel phải khoảng 1/3 cửa sổ; header, back, thu gọn/mở lại, empty state, vùng cuộn và footer truy cập được; editor còn sử dụng được ở cửa sổ hẹp/thấp. |
| P3.06 | Danh sách và chi tiết bài | Nhóm theo 3 buổi từ metadata được duyệt; trạng thái khóa/mở đúng view data; mục tiêu, yêu cầu, ba lối vào mode và thành tích thật; preview chưa có chức năng được ghi rõ và disabled. |
| P3.07 | Xem mẫu | UI bước, playback/pause/replay/tốc độ/cancel theo mockup; chỉ phát intent. Điều khiển chưa được engine hỗ trợ phải disabled; hoạt động demo thật và không thưởng XP được kiểm chứng ở giai đoạn 4–5. |
| P3.08 | Làm theo | Một chỉ dẫn hiện tại, tiến độ bước, gợi ý, kiểm tra/retry và phản hồi; trạng thái đạt lấy từ validation, không tự hoàn thành do click UI. |
| P3.09 | Thử thách | Yêu cầu độc lập, Làm lại/Nộp bài và trạng thái đang kiểm tra/lỗi; dùng cùng panel và component; kết quả đến từ controller. |
| P3.10 | Kết quả và phản hồi | Hai trạng thái đạt/chưa đạt; tiêu chí và bằng chứng, điểm/XP thực nhận, retry/danh sách/bài tiếp đúng điều kiện; không suy ra cách chấm từ mockup. |
| P3.11 | Hồ sơ và thành tích | Hợp đồng view data cho tiến độ/thành tích đã xác minh; chỉ triển khai giao diện khi thiết kế tương ứng được duyệt, không tự sáng tạo màn hình. Thiếu mockup này không chặn các nhiệm vụ độc lập. |
| P3.12 | Nghiệm thu giao diện | Ảnh ứng dụng/harness thật đối chiếu mockup ở 1366×768, 1600×900, 1920×1080 và hẹp/thấp; kiểm tra 100%/150%, wrapping, clipping, scroll, focus, disabled, footer và editor usability; ghi rõ giới hạn chưa kiểm chứng. |

P3.04–P3.12 hiện chỉ được **định nghĩa**, chưa được giao triển khai.
UI mode có thể được nghiệm thu bằng dữ liệu kiểm thử được ghi rõ; chức năng nghiệp vụ chỉ được nghiệm thu ở giai đoạn 4–5 bằng tài liệu thật.
Thiếu quyết định ảnh hưởng một mục không cản các mục độc lập, nhưng mục bị thiếu bằng chứng không được đánh dấu hoàn tất.

## Quan hệ với kế hoạch cũ

Các nhãn Phase 00–08 trong AGENTS.md và ghi chép cũ được giữ để truy vết, không phải mã tương đương với Giai đoạn 1–7 mới.
Gate baseline cũ thuộc giai đoạn 1; yêu cầu/kiến trúc thuộc 1 và 4; design thuộc 2 và P3.01–P3.03;
ribbon/catalogue/màn hình thuộc 3; vertical slice thuộc 4–5; hardening thuộc 5 và 7;
mở rộng thuộc 6; phân phối Windows thuộc 7. Kế hoạch mới không tự đóng các gate cũ còn thiếu bằng chứng.
