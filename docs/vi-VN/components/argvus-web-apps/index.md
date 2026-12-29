# ARGVUS Web Apps

Mở Web Apps từ trình khởi chạy hoặc bằng một lệnh bên dưới. Nhập tên và URL HTTP hoặc HTTPS rồi lưu. Bạn có thể tìm, mở, sửa hoặc xóa ứng dụng đã lưu.

Dùng lệnh sau để chọn GTK hoặc TUI cho Web Apps trong Trung tâm điều khiển.

```sh
argvus control-center appearance web-apps
argvus web-apps --gui
argvus web-apps --tui
argvus web-apps list
argvus web-apps create --name Example --url https://example.org
argvus web-apps edit <id> --profile isolated
argvus web-apps launch <id>
argvus web-apps remove <id> --yes
```

Trong TUI, cửa sổ có ô tìm kiếm, danh sách Web Apps và bảng chi tiết. Bảng chi tiết hiển thị tên, URL, trình duyệt, hồ sơ và nguồn biểu tượng, cùng các nút Mở, Tạo mới, Sửa và Xóa. Tab và Shift+Tab chuyển tiêu điểm giữa danh sách và các nút. Enter chạy nút đang có tiêu điểm; trong danh sách, Enter mở Web App đang chọn, hoặc tạo mới khi chưa có Web App nào. Phím mũi tên lên và xuống chọn Web App, còn con lăn chuột cuộn danh sách. Trong biểu mẫu, Tab và phím mũi tên lên xuống di chuyển giữa các trường và nút Lưu, Hủy. Enter sửa trường văn bản hoặc chuyển sang lựa chọn kế tiếp của trường có lựa chọn. Phím mũi tên trái và phải đổi trường có lựa chọn. Trong danh sách, Ctrl+N tạo mới, Ctrl+E sửa và Ctrl+Delete xóa. Trong biểu mẫu, Ctrl+S lưu. Esc đóng ứng dụng hoặc thoát biểu mẫu. Chuột có thể nhấp vào hàng, trường và nút.

Chế độ tự động ưu tiên trình duyệt mặc định tương thích, sau đó dùng trình duyệt đã cài khác nếu cần. Biểu tượng có thể lấy từ trang web, tệp, URL hình ảnh hoặc chủ đề. Hồ sơ dùng chung dùng phiên hiện tại, còn hồ sơ riêng tách cookie và cài đặt. Xóa dữ liệu hồ sơ cần xác nhận riêng.

[English reference](../../../en/components/argvus-web-apps/index.md)
