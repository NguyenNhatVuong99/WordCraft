# UDA Quest — đặc tả từ thiết kế chính thức

Nguồn: đã xem trực tiếp cả 11 PNG trong `design/`, ngày 2026-12-13.
Phạm vi lượt này: nền tảng UI P3.01–P3.03; chưa tích hợp màn hình học vào editor.
Mã P3.01–P3.03 đã được chủ sở hữu duyệt và được định nghĩa trong [MASTER_PLAN.md](MASTER_PLAN.md).

| Ảnh | Phân tích và quy tắc áp dụng |
| --- | --- |
| 01 Logo | Bảng logo màu, biểu tượng Q và biến thể đen trắng. Dùng nguyên pixel vùng wordmark màu kèm slogan (200,550)–(1240,815), không vẽ lại, không kéo méo. Không lấy tài sản từ ảnh màn hình. |
| 02 Design System | Màu, kiểu chữ, outline icon 24 px; nút primary/secondary/ghost/icon; progress, tag, mode card, checklist, step indicator và feedback dùng chung. |
| 03 Ribbon | Brand trái, bốn mục điều hướng giữa, level/XP phải, vạch chia mảnh. Cao khoảng 96 logical px; góc nút 8 px; khoảng cách 12–16 px. Default trắng; hover xanh nhạt; active xanh; disabled xám. |
| 04 Quest Panel | Editor trái còn dùng được; panel phải khoảng 1/3, header xanh nhạt, thu gọn ở góc phải, empty state giữa, CTA cam ở footer. |
| 05 Danh sách | Header, tiến độ học phần, accordion nhóm, hàng bài có trạng thái và mũi tên; nội dung dài phải cuộn. Số chương và số bài trong ảnh không là metadata thật. |
| 06 Chi tiết | Header nhóm/bài; mục tiêu và yêu cầu; ba mode card; thành tích tốt nhất ở cuối. Không hiển thị thành tích khi chưa có bằng chứng. |
| 07 Xem mẫu | Header brand + bước hiện tại; trạng thái phát; timeline bước; footer tạm dừng/xem lại/tốc độ. Thao tác thật trên tài liệu demo thuộc giai đoạn sau. |
| 08 Làm theo | Một chỉ dẫn nổi bật; timeline đã xong/hiện tại/chờ; gợi ý; footer xanh kiểm tra bước. Không đánh dấu đạt bằng thao tác UI đơn thuần. |
| 09 Thử thách | Khối yêu cầu cam nhạt; thông tin làm độc lập; footer Làm lại/Nộp bài. |
| 10 Kết quả đạt | Tiêu đề thành công; điểm và XP; từng tiêu chí xanh; footer danh sách/bài tiếp. Cúp minh họa chưa có asset riêng, không trích từ mockup. |
| 11 Chưa đạt | Banner lỗi, điểm/XP, tiêu chí lỗi đỏ và đạt xanh; phản hồi cụ thể; footer thử lại/danh sách. Số 4/10 trong ảnh không định nghĩa cách chấm. |

## Token tập trung

`crates/ui-egui/src/uda_quest/tokens.rs` là nguồn duy nhất cho component Quest:
primary #008B3E, accent #F17F50, white #FFFFFF, surface #F7F8FA,
soft green #E8F5ED, soft orange #FFF1E9, text #182B24, muted #667085,
border #E5E7EB, success #22C55E, warning #D97706, error #DC2626.
H1 22, H2 20, H3 16, body 14, phụ 13 px; heading đậm, body thường.
Spacing 8/12/16, radius 8, icon outline 24. Nút cao tối thiểu 40.
Segoe UI khi font hệ thống hỗ trợ; fallback proportional hiện hữu của WordCraft.
Chưa đăng ký Segoe UI riêng; không bundle font có bản quyền.
Chỉ áp dụng style qua child UI; không `Context::set_style` hay đổi theme editor.

## Hợp đồng component

UI chỉ nhận dữ liệu hiển thị và trả Response để controller xử lý intent.
Không giữ điểm/XP riêng, không grading hay ghi disk. `progress(None)` chỉ hiện XP,
không tự đặt ngưỡng. Checklist phân biệt chưa kiểm tra/đạt/chưa đạt.
Nút và mode card sử dụng egui Button để giữ focus, keyboard và disabled semantics.
Logo texture do caller giữ và tải một lần, lỗi decode được trả về.

Word có **3 module chính tương ứng 3 buổi học** theo yêu cầu mới, thay ví dụ 4 chương trong ảnh.
Mỗi bài tập là module độc lập, dùng chung UI và engine; chỉ hoàn thiện một bài mẫu khi tiêu chí được duyệt.
Không tự đặt tên/nội dung ba buổi, mức điểm, XP hoặc điều kiện mở khóa.
Không cần ảnh hồ sơ cá nhân cho phạm vi này.

## Kiểm chứng và giới hạn

Component tests kiểm tra nút bật/tắt, bàn phím, style isolation, dữ liệu chưa kiểm tra và logo.
Ba test chức năng đạt sau khi dùng harness có font/runtime của WordCraft.
Gallery WGPU là test thủ công (`--ignored`): hai backend đã thử không hoàn tất khởi tạo/render,
chưa có ảnh đầu ra; chi tiết lệnh và giới hạn ở TASKS.md.
Các primitive chưa tương đương toàn bộ màn hình: icon outline, timeline và trang trí cần kiểm chứng hình ảnh;
chưa có tuyên bố đạt pixel fidelity. Màn hình thực, footer ghim và navigation sẽ triển khai khi được giao.
Chưa duyệt hình ảnh ở 1366×768, 1600×900, 1920×1080, cửa sổ hẹp/thấp và Windows 100%/150%.
