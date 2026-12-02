# ARGVUS Web Apps

Mở Web Apps từ trình khởi chạy hoặc bằng một lệnh bên dưới. Nhập tên và URL HTTP hoặc HTTPS rồi lưu. Bạn có thể tìm, mở, sửa hoặc xóa ứng dụng đã lưu.

Dùng lệnh sau để chọn GTK hoặc TUI cho Web Apps trong Trung tâm điều khiển.

```sh
argvus control-center appearance web-apps
argvus web-apps --gtk
argvus web-apps --tui
argvus web-apps list
argvus web-apps create --name Example --url https://example.org
argvus web-apps edit <id> --profile isolated
argvus web-apps launch <id>
argvus web-apps remove <id> --yes
```

Chế độ tự động ưu tiên trình duyệt mặc định tương thích, sau đó dùng trình duyệt đã cài khác nếu cần. Biểu tượng có thể lấy từ trang web, tệp, URL hình ảnh hoặc chủ đề. Hồ sơ dùng chung dùng phiên hiện tại, còn hồ sơ riêng tách cookie và cài đặt. Xóa dữ liệu hồ sơ cần xác nhận riêng.

[English reference](../../../en/components/argvus-web-apps/index.md)
