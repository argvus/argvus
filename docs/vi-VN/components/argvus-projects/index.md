---
title: Dự án
description: Bộ chọn dự án và cấu hình dự án thông qua các dự án argvus.
---

`argvus projects` liệt kê và mở các dự án của bạn. Đây là lệnh đang được xử lý của `argvus`
gói và `SUPER + O` sẽ mở bộ chọn.

## Lệnh

```text
argvus projects [--gui|--tui]      chọn một dự án (SUPER + O), trong giao diện đã chọn
argvus projects open SELECTOR      open a project by position, full path or unique name
argvus projects add [--root] DIR   add a project, or a root holding projects
argvus projects remove DIR         remove a project or root
argvus projects list               print configured roots and paths
argvus projects pick [PROMPT]      print the path picked from the list, for other tools
```

##Dự án là gì

Dự án là một thư mục được liệt kê trong cấu hình (`/projects/paths`) hoặc thư mục con của
một root được liệt kê trong `/projects/roots`. Có nhiều nhất chín dự án được liệt kê: số lượng dự án
Phím tắt `SUPER + CTRL + N`. Mở một dự án tập trung vào không gian làm việc Hyprland của nó. Lần đầu tiên một
dự án mở ra, ARGVUS khởi động một thiết bị đầu cuối và trình soạn thảo được đặt trong `/projects/editor` bên trong nó.

Cấu hình được đọc và ghi thông qua `argvus config`, do đó Trung tâm điều khiển và
shell xem danh sách tương tự.

## Giao diện

`argvus projects` mở danh sách trong giao diện được chọn tại Control Center → Diện mạo → Kiểu ứng dụng → Giao diện ứng dụng → **ARGVUS Projects** (mặc định TUI). `--gui` và `--tui` chọn một giao diện cho một lần chạy. `argvus projects pick` theo cùng tùy chọn này.

TUI mở trong cửa sổ nổi 1060×700. Gõ để lọc; ↑ và ↓ chọn; Tab và Shift+Tab chuyển giữa danh sách và các nút; ← và → di chuyển giữa các nút; Enter chạy nút đang chọn; Esc đóng. Nhấp chuột và cuộn cũng hoạt động. Bảng chi tiết hiển thị đường dẫn, nhánh Git và phím tắt. Các nút là **Mở** và **Sao chép đường dẫn**.

## Không gian làm việc của dự án và thanh tác vụ

Open project workspaces appear in the workspace row. The active project shows its friendly label, path and shortcut in the tooltip. Inactive project workspaces stay hidden; the suitcase icon continues to list open projects across monitors.

Di chuột lên thư mục Dự án cạnh Tác nhân AI trong Tiện ích để xem dự án đang mở trên mọi màn hình. Nhấp vào một dự án để chuyển đến không gian làm việc của dự án đó.

Đường dẫn thư mục chuẩn xác định danh tính không gian làm việc ổn định; thay đổi thứ tự danh sách sẽ thay đổi phím tắt chứ không phải không gian làm việc. Các dự án có cùng tên thư mục vẫn tách biệt và các liên kết tượng trưng đến cùng một thư mục sẽ được loại bỏ trùng lặp. Việc khởi chạy thiết bị đầu cuối và trình soạn thảo nhắm mục tiêu rõ ràng đến không gian làm việc của dự án. Những người chỉnh sửa sử dụng lại quy trình/cửa sổ hiện có có thể giữ lại hành vi không gian làm việc của chính ứng dụng đó.

Không gian làm việc được mở trước khi cập nhật sẽ giữ nguyên các cửa sổ và tên gốc hiện có của chúng. Mở một dự án sau khi cập nhật sẽ sử dụng danh tính bắt nguồn từ đường dẫn mới của nó; đóng các cửa sổ dự án cũ khi thuận tiện. Không có liên kết hoặc di chuyển tự động nào được thực hiện vì tên cũ không xác định được thư mục một cách đáng tin cậy. Với tên thư mục trùng lặp, hãy sử dụng bộ chọn, một số hoặc đường dẫn chuẩn đầy đủ thay vì một tên mơ hồ.

Việc mở một dự án sẽ tái tạo nguyên tử `$XDG_RUNTIME_DIR/argvus/project-workspaces.json` từ danh sách dự án đã định cấu hình và các bản dịch. Đây là siêu dữ liệu phiên dành cho nhãn và chú giải công cụ của không gian làm việc, không phải cấu hình; không chỉnh sửa nó. Mở lại dự án sau khi thay đổi danh sách hoặc ngôn ngữ để làm mới nhãn của dự án. Cập nhật cả `argvus` và `argvus-shell`, cùng với cấu hình `argvus-shell` cho sự tích hợp này.

## Dự án

`argvus projects list --resolved` → `argvus launcher`

Trình khởi chạy chính dùng Quickshell/QML và công cụ Rust cục bộ để tìm ứng dụng, cửa sổ, cài đặt, thao tác, dự án, máy chủ SSH, tệp và phím tắt. Lập chỉ mục ban đầu bị tắt; cần chọn thư mục rõ ràng. Chỉ tên và đường dẫn được lập chỉ mục, không đọc nội dung tài liệu. Tệp gần đây dựa vào bản ghi XDG. Tệp ẩn bị loại trừ mặc định và không đi theo liên kết tượng trưng của thư mục.

`Super + O` mở bộ chọn trong giao diện đã chọn (mặc định TUI). **Tìm theo tên hoặc đường dẫn**. `↑` / `↓` · `Enter` · `Esc`
