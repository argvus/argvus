---
title: Chào hỏi
description: Lời chào đăng nhập bắt đầu, được vận chuyển trong gói argvus.
---

`argvus-greeter` là lời chào đăng nhập cho lời chào. Đây là thiết bị đầu cuối đầu tiên có bàn phím
giao diện người dùng phát hiện các phiên Wayland đã cài đặt, hiển thị các tài khoản với
hình đại diện và áp dụng chủ đề ARGVUS đang hoạt động cho tài khoản đã chọn.

Nó là một phần của gói `argvus`, gói duy nhất của máy tính để bàn. Nguồn của nó sống
trong `crates/argvus-greeter` của kho lưu trữ `argvus`, với tư cách là thành viên của Cargo gốc
không gian làm việc và nó được xây dựng cùng với phần còn lại của `argvus`.

Lời chào không tự xác thực người dùng. chào xử lý xác thực thông qua
PAM. Trình khởi chạy mở lời chào bằng `argvus tui-terminal`, vì vậy lời chào không
cần một chương trình đầu cuối riêng biệt.

Các tệp cấu hình lời chào được cài đặt trong `/etc/argvus`. sử dụng
`argvus greeter-setup --help` để xem các tùy chọn thiết lập mà gói cung cấp. `--enable` và `--now` cài lại `/etc/greetd/config.toml`, nhưng giữ lại mục `[initial_session]` hiện có (đăng nhập tự động đặt trong **System Administration > Users & Groups > Users**) và in `Kept automatic login from the previous greetd config`.
Để biết quy trình đăng nhập, hãy xem [Phiên](/docs/user-guide/sessions/).

Các phiên được tìm trong `/usr/share/wayland-sessions` và `/usr/share/xsessions`. Phiên X11 chỉ xuất hiện khi cả `startx` (gói `xorg-xinit`) và `Xorg` (gói `xorg-server`) đều đã được cài đặt; khi đó chúng khởi động qua `startx`. Thư mục và mục phiên không đọc được sẽ bị bỏ qua và ghi nhật ký, nên một tệp `.desktop` lỗi không che các phiên khác. `XDG_CURRENT_DESKTOP` nhận tất cả `DesktopNames` của phiên, nối bằng `:`, còn `XDG_SESSION_DESKTOP` nhận giá trị đầu tiên.

Giá trị `default` trong mục `[session]` của `greeter.toml` chọn đúng một phiên: trước tiên theo id (tên tệp `.desktop`), rồi theo tên, rồi theo `DesktopNames`. Ví dụ, `default = "hyprland"` chọn Hyprland thông thường, không phải ARGVUS. Nếu `default` là `argvus` và phiên ARGVUS chưa được cài đặt, một phiên Hyprland khác sẽ được chọn.

Tệp `greeter.toml` không hợp lệ hoặc không đọc được không ngăn việc đăng nhập: trình chào dùng giá trị mặc định và hiển thị cảnh báo trên dòng trạng thái. Danh mục bản dịch bị thiếu sẽ dùng văn bản tiếng Anh tích hợp. Nếu màn hình đăng nhập đóng bất ngờ, nó được mở lại. Sau năm lần thất bại liên tiếp, bộ tổng hợp của trình chào kết thúc và greetd khởi động lại trình chào; màn hình đăng nhập đã chạy ít nhất 60 giây sẽ đặt lại bộ đếm.

Ổ cắm chuyển giao đăng nhập cấp phép cho mỗi khách hàng bằng thông tin xác thực ngang hàng của kernel. Chỉ root, chủ sở hữu trợ giúp và tài khoản được xác thực bằng lời chào mới có thể gửi lệnh điều khiển. Các tài khoản cục bộ khác bị từ chối mặc dù ổ cắm cho phép kết nối giữa những người dùng. Khung DRM đã chuẩn bị được chia sẻ với bộ mô tả nhận master; người trợ giúp đợi bộ mô tả đó trước khi tiếp quản màn hình. Spinner được hiển thị trên tất cả màn hình đang hoạt động.

Khi trường xác thực được tập trung, các ký tự có thể in được (bao gồm `j` và `k`) sẽ nhập phản hồi. Tiêu điểm di chuyển Tab và Shift-Tab; Backspace xóa ký tự cuối cùng. Điều này áp dụng cho các lời nhắc bí mật và không bí mật.

Esc xóa văn bản đã nhập. Khi chưa nhập gì, Esc hủy lần đăng nhập đang diễn ra, kể cả lúc PAM vẫn đang xử lý, và chuyển tiêu điểm đến danh sách tài khoản. Khi phiên đã bắt đầu khởi động, lần đăng nhập không thể hủy nữa. Chọn tài khoản khác hoặc phiên khác khi đang có một lần đăng nhập mở sẽ hủy lần đó, nên mật khẩu không bao giờ được gửi tới tài khoản đã chọn trước đó.

Ctrl+U xóa trường xác thực; các tổ hợp Ctrl, Alt và Super khác không nhập ký tự nào. Thông báo từ PAM, chẳng hạn tài khoản bị khóa và số phút còn lại để mở khóa, vẫn hiển thị cùng kết quả của lần đăng nhập. Các lỗi PAM thường gặp (tài khoản bị khóa hoặc hết hạn, mật khẩu hết hạn, quá nhiều lần thử và không được phép đăng nhập) được dịch.

Khi khởi động, màn hình đăng nhập áp dụng bàn phím đã cấu hình trên hệ thống cho compositor của nó. Các thiết lập bàn phím lấy trước hết từ giá trị `XKB*` trong `/etc/vconsole.conf`, sau đó từ `/etc/X11/xorg.conf.d/00-keyboard.conf`, cuối cùng từ `KEYMAP` trong `/etc/vconsole.conf` được chuyển đổi bằng `/usr/share/systemd/kbd-model-map`. Việc này chỉ diễn ra khi `/etc/argvus/hyprland-argvus-greeter.lua` vẫn đặt `kb_layout = "us"` và không có biến thể. Bố cục khác hoặc biến thể được đặt ở đó sẽ được giữ nguyên. Nếu hệ thống không cấu hình gì hoặc việc áp dụng thất bại, bố cục giữ nguyên và đăng nhập vẫn tiếp tục. Để đổi bàn phím đăng nhập, chạy ví dụ `localectl set-x11-keymap br abnt2`; bàn phím mới được dùng lần khởi động màn hình đăng nhập tiếp theo.

Ô mật khẩu hiển thị biểu tượng bàn phím và tên bố cục đang dùng ở góc dưới bên phải, ví dụ `Portuguese (Brazil)`. Khi Caps Lock bật, cảnh báo "Caps Lock đang bật" thay thế tên bố cục bên cạnh biểu tượng. Thông tin này cập nhật trong khoảng nửa giây. Nếu compositor không báo có bàn phím nào, sẽ không hiển thị gì.

Danh sách tài khoản cuộn để hiển thị tài khoản đã chọn khi bạn điều hướng hoặc thay đổi kích thước thiết bị đầu cuối.
