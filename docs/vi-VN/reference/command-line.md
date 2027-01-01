---
title: Dòng lệnh
description: Lệnh argvus, các lệnh phụ của nó, các cờ được giữ cho các tổ hợp phím và nơi mỗi lệnh chạy.
---

`/usr/bin/argvus` là điểm vào công khai của ARGVUS. Đây là một chương trình Rust được xây dựng từ thùng `argvus-cli`. Mỗi lệnh phụ chạy bên trong chương trình đó, chạy một tệp thực thi trợ giúp từ thư mục lệnh hoặc chạy một tập lệnh đóng gói.

Chạy `argvus --help` để biết danh sách được cài đặt cùng với phiên bản của bạn. Các lệnh phụ được viết mà không có `--` ở đầu. Các biểu mẫu `--` chỉ được lưu giữ khi liên kết phím hoặc mục nhập trên màn hình sử dụng chúng.

## Nơi mỗi lệnh chạy

- **Đang xử lý:** lệnh là một thư viện của không gian làm việc và chạy bên trong `argvus`. Không có tệp thực thi riêng biệt nào tồn tại. Đó là `config`, `theme`, `i18n`, `keys`, `gpg`, `projects`, `ssh`, `terminal`, `system-monitor`, `network`, `bluetooth`, `focus status`, `widget-telemetry`, `tui-terminal`, `sensors` và `setup`.
- **Trình trợ giúp:** một tệp thực thi riêng biệt trong `/usr/lib/argvus/commands/`, được cài đặt bởi gói `argvus`. Đó là `control-center` (ứng dụng đầu cuối), `argvus-du` (ra mắt cùng với `argvus du`) và các ứng dụng GTK 4 `taskbar-calendar`, `removable-devices`, `focus` và `clock`.
- **Tệp thực thi riêng tư:** tệp thực thi mà gói khác cài đặt trong `/usr/lib/argvus/commands/`. `argvus` chỉ khởi động nó. Chúng bao gồm `session`, `start`, `tty`, `sessionctl`, `launcher`, `snippets`, `git`, `app-profiles-yazi-keymap`, `notifications`, `displayctl`, `firewall`, `accounts`, `taskbar-actions` và Điểm vào `greeter-*`.
- **Tập lệnh:** tập lệnh shell được đóng gói chạy với `/bin/sh`. Đây là các lệnh tập lệnh Hyprland được liệt kê bên dưới.

`ARGVUS_COMMANDS_DIR` thay đổi thư mục lệnh để kiểm tra và kiểm tra `DESTDIR`. Một tệp thực thi riêng tư không được tìm thấy ở đó sẽ được tra cứu trên `PATH`.

## Một cửa sổ cho mỗi ứng dụng

Hầu hết ứng dụng ARGVUS chỉ giữ một cửa sổ. Chạy lại sẽ không mở cửa sổ thứ hai. Nếu cửa sổ đã mở, Hyprland sẽ lấy tiêu điểm cho nó (và chuyển sang workspace của nó nếu nó ở workspace khác), còn lệnh mới kết thúc mà không mở gì. Điều này áp dụng cho:

- các bộ chọn trong terminal khởi chạy bằng `argvus launcher`, `clipboard`, `snippets`, `calculator`, `wallpapers`, `ai-agents` và `weather --tui`;
- lớp phủ GTK `argvus clipboard --gui` và `argvus weather --gui`. Đây là lớp phủ layer-shell không có workspace riêng, nên lệnh gọi thứ hai không làm gì: không mở bản sao và cũng không đóng cửa sổ đầu tiên. `argvus weather-location` có khóa riêng;
- `argvus control-center` và `argvus game-snake`;
- các gói độc lập `argvus-connect`, `argvus-todo`, `argvus-backup` và `argvus-wellness`, áp dụng cùng quy tắc trong kho mã của chúng.

Ngoài Hyprland không tìm thấy cửa sổ nào, nên tệp khóa `argvus-<name>.lock` trong `$XDG_RUNTIME_DIR` (hoặc `/tmp` nếu chưa đặt) sẽ quyết định.

Ngoại lệ: `argvus ferret` có thể mở nhiều cửa sổ. `argvus terminal`, `argvus spf` và `argvus yazi` không bị giới hạn một cửa sổ. `argvus viewer` không bị giới hạn một cửa sổ; mỗi lần khởi chạy sẽ mở một cửa sổ mới. `argvus files` cũng mở một cửa sổ mới mỗi lần khởi chạy.

## Lệnh phụ

| Lệnh | Chạy | Ghi chú |
| --- | --- | --- |
| `argvus config ...` | Đang xử lý | Mô hình cấu hình và công cụ. Cũng đạt được bởi `theme-switch` và `effects-toggle`. |
| `argvus theme ...` | Đang xử lý | `apply ID` là công tắc chủ đề (giống như `theme-switch`). Bản dựng chủ đề: `list` các chủ đề đã cài đặt, `check DIRECTORY` một chủ đề dựa trên các mẫu đã cài đặt, `render ID [--variant sticky\|spaced] [--accent #RRGGBB] [--output DIRECTORY]`. Xem [Giao diện và chủ đề](/docs/developer-guide/subsystems/appearance-and-themes/). |
| `argvus i18n ...` | Đang xử lý | Bản dịch: `get DOMAIN KEY [name=value...]`, `locale`, `list`, `validate [LOCALE]`. |
| `argvus keys ...` | Đang xử lý | Trình quản lý khóa SSH. `gpg` là bí danh cho các lệnh con GPG. |
| `argvus gpg ...` | Đang xử lý | Khóa GPG: `list`, `status`, `generate`, `export-public`, `export-private`, `import`, `import-private`, `delete`, `edit`, `keyserver`. |
| `argvus projects ...` | Đang xử lý | Bộ chọn dự án, trong giao diện đã chọn cho ARGVUS Projects (`--gui` hoặc `--tui` cho một lần chạy). |
| `argvus ssh ...` | Đang xử lý | Bộ chọn máy chủ SSH, trong giao diện đã chọn cho ARGVUS SSH: `[--gui\|--tui]`, `open HOST`, `list`. Trừ `list`, cần dịch vụ SSH (`sshd.service` hoặc `sshd.socket`) đang chạy. |
| `argvus terminal ...` | Đang xử lý | Cấu hình thiết bị đầu cuối ARGVUS. |
| `argvus system-monitor ...` | Đang xử lý | Giám sát hệ thống btop; `--gpu` chọn các hộp chỉ dành cho GPU và `--panel [--cpu|--mem|--gpu]` nhúng nó vào vỏ ARGVUS TUI. |
| `argvus du` | Người trợ giúp (ứng dụng đầu cuối) | Mở Trình phân tích sử dụng đĩa ARGVUS trong cửa sổ Kitty chuyên dụng và chạy ncdu. |
| `argvus network ...` | Đang xử lý | Trạng thái và điều khiển của Trình quản lý mạng (`networkctl` được giữ dưới dạng bí danh). |
| `argvus bluetooth ...` | Đang xử lý | Trạng thái và điều khiển Bluetooth (`bluetoothctl` được giữ làm bí danh). |
| `argvus widget-telemetry block ...` | Đang xử lý | Khối đo từ xa Taskbar. Đây là con đường hot của quán bar. || `argvus widget-telemetry toggle ...` | Đang xử lý | Bật và tắt các khối đo từ xa cũng như thứ tự của chúng. |
| `argvus game-snake` | Thực thi riêng tư | Trò chơi Snake cuối cùng, từ dự án `argvus-game-snake` độc lập, một gói tùy chọn. Bên ngoài một thiết bị đầu cuối, nó sẽ mở một thiết bị đầu cuối. |
| `argvus connect` | Thực thi riêng tư | ARGVUS Connect, Google Drive dưới dạng thư mục đọc và ghi, từ gói độc lập `argvus-connect`, một gói tùy chọn. Khi chưa cài đặt, lệnh dừng lại và hiển thị cách cài đặt (`sudo pacman -S argvus-connect`). Các dạng: `argvus connect [--gui\|--tui\|status\|login\|logout\|mount\|unmount\|sync]`. |
| `argvus todo` | Thực thi riêng tư | ARGVUS TODO, trình quản lý công việc cục bộ (dự án, mục và công việc) với cửa sổ GTK và TUI, từ gói độc lập `argvus-todo`, một gói tùy chọn. Khi chưa cài đặt, lệnh dừng lại và hiển thị cách cài đặt (`sudo pacman -S argvus-todo`). Các dạng: `argvus todo [--gui\|--tui\|quick-add\|backup\|backups\|verify\|restore\|export-json\|import-json]`. Mọi đối số đều được chuyển tiếp nguyên vẹn. |
| `argvus backup` | Thực thi riêng tư | ARGVUS Backup, công cụ sao lưu dựa trên restic với cửa sổ GTK và TUI, từ gói độc lập `argvus-backup`, một gói tùy chọn. Khi chưa cài đặt, lệnh dừng lại và hiển thị cách cài đặt (`sudo pacman -S argvus-backup`). Các dạng: `argvus backup [--gui\|--tui\|quick\|presets\|run\|snapshots\|restore\|status]`. Mọi đối số đều được chuyển tiếp nguyên vẹn. |
| `argvus wellness` | Thực thi riêng tư | ARGVUS Wellness, nhắc nghỉ mắt, uống nước và vận động, với cửa sổ GTK và TUI, từ gói độc lập `argvus-wellness`, một gói tùy chọn. Khi chưa cài đặt, lệnh dừng lại và hiển thị cách cài đặt (`sudo pacman -S argvus-wellness`). Các dạng: `argvus wellness [--gui\|--tui\|status\|hydration\|break\|done\|snooze\|skip\|pause\|resume\|stats]`. Mọi đối số đều được chuyển tiếp nguyên vẹn. |
| `argvus viewer` | Thực thi riêng tư | ARGVUS Viewer, trình xem hình ảnh và PDF với cửa sổ GTK, từ gói độc lập `argvus-viewer`, mà `argvus` cài đặt như một phụ thuộc. Khi chưa cài đặt, lệnh dừng lại và hiển thị cách cài đặt (`sudo pacman -S argvus-viewer`). Dạng lệnh: `argvus viewer [--fullscreen] [--slideshow] [--page NUMBER] [PATH...]`. Mọi đối số được chuyển tiếp nguyên vẹn. |
| `argvus files` | Thực thi riêng tư | ARGVUS Files, trình quản lý tệp với cửa sổ GTK 4, từ gói độc lập `argvus-files`, mà `argvus` cài đặt như một phụ thuộc. Khi chưa cài đặt, lệnh dừng lại và hiển thị cách cài đặt (`sudo pacman -S argvus-files`). Dạng: `argvus files [--select] [--split] [PATH...]`. Mọi đối số được chuyển tiếp nguyên vẹn. |
| `argvus wallpapers [--gui\|--tui]` | Bộ điều phối → cửa sổ GTK hoặc thư viện trong terminal | ARGVUS Wallpapers, thư viện hình nền. Không có cờ, lệnh mở giao diện đã chọn cho ARGVUS Wallpapers trong Giao diện ứng dụng (mặc định là thư viện trong terminal); `--tui` mở thư viện trong terminal và `--gui` mở cửa sổ GTK, chỉ cho một lần chạy. |
| `argvus firewall` | Thực thi riêng tư | ARGVUS Firewall, tường lửa của máy tính này, có cửa sổ GTK và TUI, từ gói `argvus-firewall`. Không có lệnh thì mở giao diện đã chọn cho ARGVUS Firewall. Dạng lệnh: `argvus firewall [--gui\|--tui]`, `on [--yes]`, `off`, `status [--json]`, `rules`, `apply FILE [--yes]`, `export`. |
| `argvus control-center [page]` | Người trợ giúp (ứng dụng đầu cuối) | Mở Trung tâm điều khiển hoặc tập trung vào cửa sổ đã mở. |
| `argvus welcome [--if-needed]` | Người điều phối → Trung tâm điều khiển | Mở trang Chào mừng tích hợp trong Trung tâm điều khiển. `--if-needed` mở một lần trừ khi tiến trình của mỗi người dùng ghi lại rằng Chào mừng đã được hiển thị, hoàn thành hoặc loại bỏ. |
| `argvus taskbar-calendar [args]` | Ứng dụng GTK 4 | Mặc định là `toggle`. |
| `argvus removable-devices [args]` | Ứng dụng GTK 4 | Mặc định là `menu`. |
| `argvus focus [--toggle] [--start\|--pause] [--x X --y Y] [--bar-bottom PX --bar-right PX]` | Ứng dụng GTK 4 | Cửa sổ bật lên tiêu điểm ARGVUS. Một phiên bản mỗi phiên. |
| `argvus focus status --taskbar [--follow]` | Đang xử lý | Phát ra chỉ báo thanh tác vụ Focus dưới dạng Taskbar JSON; Luồng `--follow` thay đổi mà không tải GTK. |
| `argvus capture ...` | Tệp thực thi riêng | Chụp ảnh màn hình, ghi hình màn hình, đọc văn bản và lịch sử chụp. Xem mục ARGVUS Capture bên dưới. |
| `argvus clock [--toggle] [--background] [--page PAGE] [--x X --y Y] [--bar-bottom PX --bar-right PX]` | Ứng dụng GTK 4 | Cửa sổ bật lên Đồng hồ ARGVUS. Một phiên bản mỗi phiên; `--background` duy trì cảnh báo hoạt động mà không cần cửa sổ bật lên. |
| `argvus loading-theme ...` | `splash` được đóng gói tại `/usr/lib/argvus/loading-theme/splash` | Lớp phủ tải lại phiên trực tiếp; một chuyển đổi chủ đề không sử dụng nó. |
| `argvus session`, `start`, `tty`, `sessionctl` | Tệp thực thi riêng tư | Điểm vào phiên và bộ điều khiển phiên. |
| `argvus greeter`, `greeter-session`, `greeter-tui`, `greeter-setup` | Tệp thực thi riêng tư | Điểm vào chào mừng. |
| `argvus accounts` | Tệp thực thi riêng tư | Công cụ tài khoản. |
| `argvus launcher`, `snippets`, `git` | Tệp thực thi riêng tư | Công cụ khởi chạy và chọn. |
| `argvus tui-terminal` | Đang xử lý | Trình bao bọc thiết bị đầu cuối cho các ứng dụng TUI. |
| `argvus sensors` | Đang xử lý | Tổng quan về nhiệt độ trực tiếp từ `sensors -j`. |
| `argvus virtualization [environment]` | Đang xử lý | Hiển thị hypervisor của máy này, hoặc `none` trên phần cứng vật lý. `environment` hiển thị các biến phiên cho máy ảo (`ARGVUS_VIRTUALIZATION`, `ARGVUS_VM_RENDERER`, `AQ_NO_MODIFIERS` và khi dùng kết xuất phần mềm, `LIBGL_ALWAYS_SOFTWARE`, `ARGVUS_LOW_POWER`). Xem [Máy ảo](/docs/user-guide/virtual-machines/). |
| `app-profiles-yazi-keymap` | Thực thi riêng tư | Người trợ giúp sơ đồ bàn phím. |
| `argvus notifications`, `displayctl`, `taskbar-actions` | Tệp thực thi riêng tư | Thông báo, hiển thị và hành động trên thanh tác vụ. |
| `argvus setup [options]` | Đang xử lý | Sao chép các giá trị mặc định được đóng gói vào cấu hình người dùng. Xem bên dưới. |

Chỉ báo thông báo theo dõi chế độ Không làm phiền của Dunst bằng `argvus notifications taskbar --follow`. Khi không thể theo dõi sự kiện, thanh tác vụ chạy lệnh kiểm tra trạng thái hiện có mỗi hai giây.

Chỉ báo ghi hình nhận trạng thái từ `argvus capture video status --taskbar --follow`, mỗi thay đổi là một dòng JSON. Khi không thể theo dõi sự kiện, thanh tác vụ chạy `argvus capture video status` mỗi giây một lần.

Các đối số được chuyển tiếp không thay đổi, bao gồm khoảng trắng và giá trị trống. Đầu vào, đầu ra, lỗi, tín hiệu và trạng thái thoát tiêu chuẩn thuộc về lệnh chạy. Tên không xác định không thành công với gợi ý chạy `argvus --help`. Lệnh chạy trong quá trình sẽ từ chối một đối số không hợp lệ UTF-8 (trạng thái thoát 2) thay vì chuyển một giá trị đã thay đổi vào; các lệnh chạy một chương trình riêng biệt sẽ nhận được các byte không thay đổi.

## Cờ và bí danh

Những tên này tồn tại để các tổ hợp phím, mục trên màn hình và các tập lệnh cũ hơn tiếp tục hoạt động. Thích biểu mẫu lệnh phụ trong mã mới.

| Cờ hoặc bí danh | Tương đương |
| --- | --- |
| `--control-center`, `--about`, `--default-apps` | `control-center` (với các trang `about` và `apps`) |
| `--printers` / `argvus printers` | `control-center printers` |
| Trang `--displays`, `--monitors` | `control-center displays` |
| `--network-interfaces` | `control-center network interfaces` |
| `--system-monitor`, `--terminal`, `--game-snake` | `system-monitor`, `terminal`, `game-snake` |
| `--calendar`, `--removable-devices`, `--storage` | `taskbar-calendar`, `removable-devices` |
| `--focus`, `--clock` | `focus`, `clock` |
| `--spf`, `--superfile` | trình quản lý tệp (`spf`) |
| `--yazi`, `--yazy` | trình duyệt tệp (`yazi`) |
| `--setup` | `setup` |
| `--start-desktop` | bắt đầu `tty` (không có đối số nào được chuyển tiếp) |
| `--version`, `-V`, `version` | in `ARGVUS <version>` |
| `help`, `--help`, `-h` | in cách sử dụng || `networkctl`, `bluetoothctl` | `network`, `bluetooth` |
| `widget-telemetry-toggle`, `widget-telemetry-block` | `widget-telemetry toggle`, `widget-telemetry block` |
| `theme-switch` | `config theme-apply` |
| `effects-toggle` | `config effects` |

Trung tâm điều khiển chấp nhận cờ trang cũ làm đối số đầu tiên và ánh xạ chúng tới tên trang. Ví dụ: `--apps` trở thành `apps`, `--keyboard-layout` trở thành `locale` và `--hostname` trở thành `system`.

## Lệnh kịch bản Hyprland

Các tập lệnh này chạy các tập lệnh đóng gói và được cấu hình Hyprland sử dụng:

`scratchpad`, `spaces-switch`, `toggle-sidebar`, `brightness-switch`, `toggle-mode`, `keep-awake [status|status-json|on|off|toggle]`, `hypr-power-menu`.

`argvus hypr-screenshot` là tên cũ của `argvus capture`, các tùy chọn của nó được chuyển sang `argvus capture`. Bản sao `hypr-screenshot.sh` trong cấu hình người dùng vẫn chỉ thay thế tuyến này. Xem mục ARGVUS Capture bên dưới.

Một tập lệnh trong cấu hình của người dùng sẽ ghi đè tập lệnh được đóng gói. Thứ tự tra cứu: bản sao cấu hình của người dùng, sau đó là bản sao dữ liệu ARGVUS, sau đó là bản sao trạng thái, sau đó là bản sao được tạo và chỉ sau đó là tệp được đóng gói trong `/usr/share/argvus`.

## ARGVUS Emoji

`.desktop`: `/usr/share/applications/argvus-emoji.desktop` · `Exec=argvus emoji-picker` · `Icon=argvus-emoji`.

`argvus emoji-picker` (`Super + .`). ←↑↓→  Tab   / Tìm theo tên hoặc từ khóa   Enter Chèn   Ctrl+C Sao chép   Ctrl+D Yêu thích   Esc.

Trình chọn mở ở mục Tất cả. Phím mũi tên trái và phải đổi danh mục. Trong phiên bản terminal (`--tui`), Tab chuyển tiêu điểm lần lượt qua danh sách, Chèn, Sao chép và Yêu thích; Shift+Tab đi ngược lại. Enter chạy nút đang có tiêu điểm; từ danh sách, Enter chèn emoji. Khi một nút đang có tiêu điểm, phím mũi tên trái và phải chọn tông màu da. Phím mũi tên lên và xuống di chuyển trong danh sách emoji.

## Ví dụ

```sh
argvus control-center displays
argvus taskbar-calendar toggle
argvus widget-telemetry block header system
argvus widget-telemetry toggle status
argvus i18n get widget-telemetry label.device
argvus config get /appearance/theme
argvus network status
argvus bluetooth status
argvus gpg list
```

## Thiết lập

`argvus setup` sao chép các giá trị mặc định được đóng gói từ `/usr/share/argvus/<app>` sang `~/.config/argvus/data/<app>` để bạn có thể tùy chỉnh chúng. Nó không bao giờ chỉnh sửa các tập tin đóng gói.

```sh
argvus setup --copy <app>          # copy one packaged app
argvus setup --copy-all            # copy every packaged app directory
argvus setup --copy <app> --force  # back up the existing destination first
argvus setup --copy <app> --dry-run
```

Một điểm đến đã tồn tại sẽ được báo cáo và để yên, trừ khi `--force` được cung cấp. Với `--force`, thư mục hiện có được đổi tên thành `<name>.bak-<timestamp>` trước khi sao chép.

Ứng dụng `argvus` rất đặc biệt: nó sao chép nội dung của thư mục được đóng gói vào thư mục gốc cấu hình. Vì gốc cấu hình đã tồn tại khi chạy thiết lập nên `--copy argvus` cần `--force` trong mã hiện tại.

Thiết lập xác nhận mọi tùy chọn trước khi nó thay đổi bất cứ điều gì. Từ chối tên ứng dụng không hợp lệ (trống, bắt đầu bằng `.` hoặc chứa `/`).

## Phiên và tải lại

`SUPER + SHIFT + R` chạy `argvus sessionctl reload`. Bộ điều khiển phiên áp dụng cấu hình đã tạo và chỉ khởi động lại các thành phần mà nó sở hữu. Nó không sao chép `/usr/share/argvus` vào thư mục chính và nó không thay thế tệp JSON không đúng định dạng.

## Ánh sáng ban đêm

Mở **Máy tính để bàn & Đầu vào > Hiển thị > Đèn ngủ** hoặc chạy `argvus control-center displays night-light`. Định cấu hình nhiệt độ, kích hoạt thủ công và lịch trình cục bộ cố định thông qua `argvus config display night-light`. Xem [Ánh sáng ban đêm](/docs/user-guide/night-light/) để biết các yêu cầu về lệnh, trạng thái và thời gian chạy.

`argvus tui-terminal --frame TITLE FOOTER COMMAND [ARG...]` chạy lệnh tương tác bên trong khung thiết bị đầu cuối ARGVUS được chia sẻ. Ctrl+E đóng khung; người gọi nó cung cấp phần chân trang được bản địa hóa. Sử dụng lệnh này bên trong thiết bị đầu cuối hoặc khi lệnh được truyền tới `argvus tui-terminal --term kitty -- ...`. Khung luôn chiếm chuột và giữ 10.000 dòng lịch sử. Khi lệnh yêu cầu báo cáo chuột, khung chuyển tiếp các cú nhấp, thao tác kéo và sự kiện bánh xe tới lệnh. Nếu không, bánh xe cuộn lịch sử của khung đối với lệnh ở màn hình chính (tiêu đề hiển thị “↑ N”, số dòng đã cuộn lên), và gửi phím mũi tên tới lệnh toàn màn hình. Kéo bằng nút trái chọn văn bản trong vùng nội dung và sao chép vào clipboard khi thả nút. Gõ phím hoặc dán sẽ quay về màn hình trực tiếp.

`argvus tui-terminal --term kitty --profile ai-agents` sử dụng cấu hình Kitty chuyên dụng với các tab ẩn và chỉ các phím tắt trong khay nhớ tạm. Người gọi cung cấp lệnh và tiêu đề; vị trí cửa sổ được xử lý theo quy tắc Hyprland cho lớp `argvus-ai`.

## Trình khởi chạy và tìm kiếm

`argvus control-center launcher` · `argvus launcher`

`argvus config get /launcher --effective`

Cấu hình tìm kiếm: Yêu thích, Hiển thị tệp gần đây, Lập chỉ mục tên tệp, Thư mục được lập chỉ mục, Thư mục bị loại trừ, Tạm dừng lập chỉ mục, Bao gồm tệp ẩn, Giảm hoạt ảnh.

`argvus launcher-engine serve`: JSON Lines. `argvus control-center --search-catalog`: JSON. `argvus control-center --search-id ID`. `argvus projects list --resolved`.

Mở từ trình khởi chạy ứng dụng: **ARGVUS Theme Selector** · **ARGVUS Layout Mode**.

**ARGVUS Layout Mode** (`argvus layout-mode-menu`) (SUPER + Shift + M). Chọn chế độ bố cục, cách sắp xếp cửa sổ và vị trí thanh tác vụ. **Tab**: Sticky / Spaced ⇄ Tile / Floating · Top / Bottom. **↑ / ↓ / ← / →**: Chọn. **Enter**: Áp dụng. **Esc**: Đóng. Khi áp dụng bố cục, hình nền hiện tại được giữ nguyên.

Bộ chọn giao diện và chế độ hiển thị tiến trình trong cửa sổ của mình, không có màn hình chờ phiên. Vị trí cuối của thanh tác vụ được chuẩn bị trước khi tải lại; các lần khởi động lại cần thiết được gộp trong một giao dịch systemd.

`argvus-lifecycle` · `SUPER + Esc`

`argvus lock` · Hyprlock

ARGVUS Lifecycle tuân theo bán kính bo góc thực tế của cửa sổ và thiết lập làm mờ toàn cục của Hyprland. Khi bật hoạt ảnh, ứng dụng luôn dùng hiệu ứng mờ dần.

Khi Lifecycle mở, thao tác nhấp và cuộn trên màn hình nền bị chặn trên mọi màn hình, còn các phím tắt thông thường của Hyprland tạm ngừng.

## ARGVUS Keybindings

`argvus keybindings` · `SUPER + Shift + ?`

`↑ / ↓` Di chuyển · `Tab` Đổi bảng · `/` Tìm kiếm · `Esc` Đóng

Các góc của bảng dùng độ bo góc được đặt trong Trung tâm điều khiển hoặc bộ chọn chế độ.

**ARGVUS Bảng tạm** · `argvus clipboard` · `Super + H` · `↑` `↓` (Điều hướng) · `/` (Tìm kiếm) · `Enter` (Sao chép) · `Delete` (Xóa lịch sử) · `Esc` (Đóng)

**ARGVUS Bảng tạm (TUI)** · `argvus clipboard --tui` · `↑` `↓` (Điều hướng) · Gõ (Tìm kiếm) · `Enter` (Sao chép) · `Ctrl+D` (Xóa lịch sử) · `Esc` (Đóng)

**ARGVUS Thời gian chờ khóa** · `argvus idle-timeout` · `Super + Shift + L` · `↑` `↓` (Điều hướng) · `Enter` (Chọn) · `Esc` (Đóng)

**ARGVUS Comment** · `argvus weather` · `Super + Shift + W` · Bây giờ · 24 giờ tới · 7 ngày

- `argvus weather --gui` · Theo giờ / Theo ngày · Tab Thẻ · ←/→ Điều hướng · R Cập nhật · L Địa điểm · U Đơn vị nhiệt độ · Esc Đóng
- `argvus weather --tui` · Bây giờ / 24 giờ tới / 7 ngày · `Tab` / `← →` Thẻ · `↑ ↓` Cuộn · `R` Làm mới · `L` Vị trí · `Esc` Đóng

Địa điểm · `argvus weather-location`

**Thao tác** → **Đơn vị nhiệt độ** · `Enter` · °C ↔ °F

## ARGVUS Trình tạo mật khẩu

**ARGVUS Trình tạo mật khẩu** · `argvus password-generator` · `Super + Shift + P` · Phóng → **ARGVUS Password Generator**

Control Center → Diện mạo → Kiểu ứng dụng → Giao diện ứng dụng → ARGVUS Password Generator · TUI (Mặc định) / GTK

- **Ngẫu nhiên** · 8–100 ký tự · Chữ số · Ký hiệu
- **Từ** · 3–20 phần · Bắt đầu bằng chữ hoa · Dùng từ đầy đủ
- **PIN** · 3–12

`↑` `↓` / `Tab` Điều hướng · `←` `→` Chọn kiểu mật khẩu / Ký tự / Phần · `Enter` / `Space` Bật/ tắt

`C` **Sao chép mật khẩu** · `R` **Tạo mật khẩu mới** · `Esc` Đóng

### ARGVUS Emoji / ARGVUS Clipboard

```sh
argvus emoji-picker --tui
argvus emoji-picker --gui
argvus clipboard --tui
argvus clipboard --gui
```

### ARGVUS Launcher (TUI)

```sh
argvus launcher --tui
argvus launcher --gui
```

### ARGVUS AI Agents / ARGVUS Removable Devices (TUI)

```sh
argvus ai-agents --tui
argvus-ai uninstall --tui
argvus removable-devices --tui
argvus removable-devices --tui devices
```

Enter mở tác nhân trong cửa sổ riêng và đóng trình chọn.

### ARGVUS Calculator (TUI)

```sh
argvus calculator --tui
argvus calculator --gui
```

- `F2` · ⚙
- `F3` · Lịch sử

### ARGVUS Snippets (TUI)

```sh
argvus snippets --tui
argvus snippets --gui
```

### ARGVUS Wallpapers (TUI)

```sh
argvus wallpapers --tui
argvus wallpapers --gui
```

Phím mũi tên di chuyển lựa chọn; `/` hoặc gõ phím để tìm kiếm; `Enter` chọn; `Tab` chuyển giữa ô tìm kiếm và lưới; `Esc` xóa tìm kiếm, quay lại, rồi đóng.

### ARGVUS TUI

Các ứng dụng TUI của ARGVUS mở trong cửa sổ nổi ở giữa màn hình, không có thẻ. Nền của Launcher được làm mờ khi bật độ trong suốt và hiệu ứng làm mờ.

**ARGVUS Emoji (TUI)** · 110 × 28 ô

`Enter` Chèn · `Ctrl+C` Sao chép

Nhấp vào danh mục, emoji, ngôi sao hoặc nút; con lăn chuột cuộn danh sách.

## ARGVUS Capture

```text
argvus capture
argvus capture image [region|window|monitor|all] [--delay SECONDS] [--cursor] [--copy|--save|--annotate]
argvus capture video [toggle|stop|status] [region|window|monitor]
argvus capture text [region|window|monitor] [--lang LANGUAGE] [--stdout]
argvus capture history [--gui|--tui]
argvus capture video status --taskbar --follow
```

`argvus capture` mở lớp phủ. `region` mở lớp phủ ở chế độ tương ứng. `window`, `monitor` và `all` thực hiện ngay: `image` chụp ảnh, `video toggle` bắt đầu hoặc tạm dừng ghi, và `text` đọc văn bản. `video stop` lưu bản ghi. `video status` in một dòng trạng thái, còn `video status --taskbar --follow` truyền trạng thái cho thanh tác vụ. `history` mở lịch sử ở giao diện đã chọn trong Diện mạo, trừ khi có `--gui` hoặc `--tui`.

`--delay` nhận `0`, `3`, `5` hoặc `10` giây. `argvus capture --help` in hướng dẫn sử dụng. Phím, tùy chọn và tệp được mô tả trong [ARGVUS Capture](/docs/components/argvus-capture/).

## OCR · Tesseract

```text
argvus ocr
argvus ocr --active-window --stdout
argvus ocr --lang por
argvus ocr --region '0,0 800x600' --stdout
argvus ocr languages
argvus ocr languages --json
argvus ocr language por
```

Dùng `--lang` kèm mã mô hình cho một lần chụp. Tùy chọn đã lưu được giữ nguyên.

`tesseract` · `tesseract-data-eng` · `tesseract-data-por` · `grim`

`argvus ocr` không có `--active-window` hoặc `--region` sẽ yêu cầu ARGVUS Capture chọn vùng. Vùng được chọn trong ARGVUS Capture ở chế độ Văn bản. `slurp` không còn được dùng.

## Orca · AT-SPI

```text
argvus accessibility reader
argvus accessibility reader start
argvus accessibility scale
argvus accessibility scale MONITOR VALUE
argvus accessibility contrast on
argvus accessibility contrast off
argvus accessibility motion on
argvus accessibility motion off
argvus accessibility motion
```

## Đọc chính tả · whisper.cpp


```text
argvus dictation language pt
argvus dictation toggle
argvus dictation stop
argvus dictation cancel
argvus dictation status
```

`auto` · `en` · `pt`

`argvus dictation model import FILE`

**Nhận dạng giọng nói** · GTK / TUI. Chọn giao diện xem bản chép lời trong Giao diện ứng dụng. Chỉ báo ghi âm luôn dùng GTK.

- GTK · `Enter` Dừng · `Esc` Thôi
- GTK / TUI · `Enter` Sao chép · `Esc` Đóng
  > Bạn chưa sao chép bản chép lời. Bạn có chắc muốn đóng cửa sổ không?

Micrô đang bị tắt tiếng. Hãy bật tiếng micrô để sử dụng tính năng đọc chính tả.

### Công cụ hỗ trợ · `argvus-assistive-tools`

- Trình đọc màn hình (Orca) · `Super+Ctrl+S` · `argvus screen-reader toggle`
- Nhận dạng giọng nói (Whisper) · `Super+Ctrl+D` · `argvus dictation toggle`

Nếu Orca đang chạy, trình đọc sẽ tự khởi động lại khi ngôn ngữ giao diện ARGVUS thay đổi.
