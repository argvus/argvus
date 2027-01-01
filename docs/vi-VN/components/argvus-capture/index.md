---
title: ARGVUS Capture
description: Chụp ảnh màn hình, ghi hình màn hình, đọc văn bản và mã QR, ảnh ghim và lịch sử chụp, thao tác bằng bàn phím hoặc chuột.
---

ARGVUS Capture chụp ảnh màn hình và ghi hình màn hình. Nó cũng đọc văn bản và mã QR từ một hình ảnh. Nó thay thế cho tập lệnh `hyprshot` cũ. Nó hoạt động với một vùng, một cửa sổ, một màn hình hoặc tất cả màn hình.

Mở bằng phím **Print**, hoặc chạy:

```sh
argvus capture                 # mở lớp phủ ở chế độ Hình ảnh
argvus capture image window    # chụp cửa sổ đang lấy nét ngay bây giờ
argvus capture video toggle    # bắt đầu hoặc tạm dừng ghi màn hình đang lấy nét
argvus capture text region     # chọn một vùng và đọc văn bản của nó
argvus capture history --gui   # mở lịch sử dưới dạng cửa sổ
```

Lớp phủ bao phủ màn hình. Chọn một chế độ và phạm vi, sau đó nhấn **Enter** hoặc nhấp đúp vào vùng đã chọn.

## Lệnh

```text
argvus capture
argvus capture image [region|window|monitor|all] [--delay SECONDS] [--cursor] [--copy|--save|--annotate]
argvus capture video [toggle|stop|status] [region|window|monitor]
argvus capture text [region|window|monitor] [--lang LANGUAGE] [--stdout]
argvus capture history [--gui|--tui]
```

- `image` không có phạm vi, hoặc với `region`, mở lớp phủ. Với `window`, `monitor` hoặc `all`, nó chụp ngay.
- `--delay` nhận các giá trị `0`, `3`, `5` hoặc `10` giây. Bộ đếm ngược hiển thị trước.
- `--cursor` đưa con trỏ vào hình ảnh.
- `--copy`, `--save` và `--annotate` chọn hành động chỉ cho lần chụp này. Nếu không có các tùy chọn này, lần chụp ngay (`window`, `monitor` hoặc `all`) được lưu và sao chép. Một vùng trong lớp phủ dùng hành động đặt trong Tùy chọn.
- `video toggle` không có phạm vi sẽ ghi màn hình đang lấy nét. `video region` mở lớp phủ ở chế độ Video. `video window` ghi cửa sổ đang lấy nét. `all` không dùng được cho bản ghi.
- `video stop` dừng ghi và lưu tệp.
- `video status` in một dòng trạng thái. `video status --taskbar --follow` in một dòng JSON mỗi khi trạng thái thay đổi. Thanh tác vụ dùng dạng này.
- `text` đọc văn bản của vùng đã chọn. `--lang` nhận mã ngôn ngữ, ví dụ `por`. `--stdout` in văn bản thay vì hiển thị.
- `history` liệt kê các lần chụp. Giao diện của nó theo tùy chọn trong Giao diện. Xem mục Lịch sử bên dưới.

`argvus capture --help` in hướng dẫn sử dụng.

## Phím tắt

Các phím tắt mặc định được liệt kê trong [Phím tắt](/docs/argvus-hyprland/keyboard-shortcuts/).

| Phím tắt | Hành động |
| --- | --- |
| `Print` | Mở ARGVUS Capture |
| `SHIFT + Print` | Mở lịch sử chụp (`argvus capture history`) |
| `SUPER + Print` | Chụp cửa sổ đang lấy nét (không cần nhấp chuột) |
| `SUPER + Shift + Print` | Chụp màn hình đang lấy nét |
| `SUPER + Ctrl + Print` | Đọc văn bản (`argvus ocr`, xem mục Văn bản và mã QR) |
| `SUPER + G` | Bắt đầu, tạm dừng hoặc tiếp tục ghi màn hình |
| `SUPER + Shift + G` | Dừng và lưu bản ghi |

## Phím trong lớp phủ

Mỗi phím hoạt động ở các chế độ được liệt kê. Phím không được liệt kê cho một chế độ sẽ không làm gì ở chế độ đó.

| Phím | Hành động | Chế độ |
| --- | --- | --- |
| `1` | Chế độ Hình ảnh | Tất cả |
| `2` | Chế độ Video | Tất cả |
| `3` | Chế độ Văn bản | Tất cả |
| `R` | Vùng | Tất cả |
| `W` | Cửa sổ | Tất cả |
| `M` | Màn hình | Tất cả |
| `A` | Tất cả màn hình | Hình ảnh |
| `D` | Độ trễ: luân phiên 0, 3, 5 và 10 giây | Tất cả |
| `K` | Đưa con trỏ vào | Hình ảnh |
| `O` | Âm thanh hệ thống trong bản ghi | Video |
| `N` | Micrô trong bản ghi | Video |
| `L` | Ngôn ngữ cho văn bản | Văn bản |
| `C` | Sao chép hình ảnh | Hình ảnh |
| `S` | Lưu và sao chép hình ảnh | Hình ảnh |
| `E` | Chú thích | Hình ảnh |
| `T` | Trích xuất văn bản | Hình ảnh |
| `Q` | Đọc mã QR | Hình ảnh, Văn bản |
| `P` | Ghim hình ảnh lên màn hình | Hình ảnh |
| `H` | Mở lịch sử | Tất cả |
| `?` hoặc `F1` | Hiện trợ giúp | Tất cả |
| `Esc` | Quay lại | Tất cả |
| `Enter` | Chạy hành động chính của chế độ | Tất cả |
| Các phím mũi tên | Di chuyển chữ thập, vùng chọn hoặc mục tiêu | Tất cả |
| `Ctrl` + mũi tên | Di chuyển một điểm ảnh | Tất cả |
| `Shift` + mũi tên | Đổi kích thước vùng chọn | Tất cả |
| `Space` | Đặt góc thứ nhất, rồi góc thứ hai | Tất cả |
| `Tab` | Cửa sổ, màn hình hoặc nút điều khiển tiếp theo | Tất cả |

Các chữ cái hoạt động ở dạng viết hoa hoặc viết thường. Nếu **Sau khi chọn một vùng** được đặt thành **Chờ phím thao tác**, hãy nhấn một trong các phím thao tác (`C`, `S`, `E`, `T`, `Q` hoặc `P`) sau khi chọn vùng. Ở chế độ Văn bản, `Enter` đọc văn bản. Ở chế độ Video, `Enter` bắt đầu ghi.

## Chuột

Chuột làm cùng việc như bàn phím.

- Di chuyển con trỏ để làm nổi bật một cửa sổ hoặc màn hình.
- Kéo để chọn một vùng. Kéo bên trong vùng chọn để di chuyển nó, hoặc kéo các cạnh để đổi kích thước.
- Nhấp đúp để xác nhận vùng được làm nổi bật.
- Nhấp chuột phải để quay lại.

## Hình ảnh

- **Sao chép** đưa hình ảnh vào bộ nhớ tạm.
- **Lưu và sao chép** lưu một tệp PNG và sao chép nó. Nếu không lưu được tệp, hình ảnh vẫn nằm trong bộ nhớ tạm và một thông báo cho biết điều đó.
- **Chú thích** lưu hình ảnh và mở nó trong trình soạn chú thích (`satty`). Tệp gốc không thay đổi. Bản đã chú thích được lưu cạnh đó, với `- annotated` trong tên.
- **Trích xuất văn bản** và **Đọc mã QR** được mô tả bên dưới.
- **Ghim** lưu hình ảnh và hiển thị nó trong một cửa sổ nhỏ phía trên các cửa sổ khác. Xem mục Ghim.
- **Độ trễ** chờ trước khi chụp, có bộ đếm ngược. Khởi động lại ARGVUS Capture trong khi đếm ngược sẽ hủy nó. Nhấp vào bộ đếm ngược cũng hủy nó.

Mỗi hình ảnh được lưu sẽ có một thông báo. Thông báo có **Mở**, **Mở thư mục** và **Chú thích**.

## Ghi hình

- Nhấn `2` để mở chế độ Video. Chọn một vùng và nhấn **Enter**. Một viền mỏng đánh dấu vùng đang ghi.
- **SUPER + G** ghi màn hình đang lấy nét. Nhấn lại để tạm dừng, và nhấn lần nữa để tiếp tục.
- **SUPER + Shift + G** dừng ghi và lưu tệp. Sau đó có một thông báo với **Mở** và **Mở thư mục**.
- Bản ghi được ghi bằng `gpu-screen-recorder`. Chúng tiếp tục chạy ngay cả khi lệnh đã khởi động chúng kết thúc.
- Âm thanh hệ thống và micrô được trộn vào một rãnh âm thanh. Bật hoặc tắt chúng bằng `O` và `N` trong lớp phủ, hoặc trong Tùy chọn.

**Hạn chế đã biết:** bản ghi cửa sổ ghi lại vị trí của cửa sổ. Nó không theo cửa sổ khi cửa sổ di chuyển.

Chỉ báo trên thanh tác vụ hiển thị trạng thái ghi. Chú thích của nó cũng cho biết khi nào micrô đang được ghi.

## Văn bản và mã QR

- **Văn bản** cần gói tùy chọn `argvus-assistive-tools` và ít nhất một ngôn ngữ Tesseract. Nếu thiếu, lớp phủ hiển thị: "Cài đặt argvus-assistive-tools và một ngôn ngữ Tesseract để trích xuất văn bản".
- Nếu không có `--stdout`, văn bản được hiển thị bởi `argvus ocr`. Nếu có `--stdout`, văn bản được in ra.
- Nhấn `L` ở chế độ Văn bản, hoặc dùng `--lang`, để chọn một ngôn ngữ đã cài khác cho một lần chụp. Ngôn ngữ đã lưu không thay đổi.
- **SUPER + Ctrl + Print** chạy `argvus ocr`. Việc chọn vùng mở ARGVUS Capture ở chế độ Văn bản. Phím tắt chỉ được tạo khi các công cụ hỗ trợ đã được cài đặt.
- **Mã QR:** `Q` đọc các mã trong hình ảnh. Các mã được hiển thị dưới dạng văn bản trong một cửa sổ. Chúng không bao giờ được mở, vì một mã có thể chứa bất kỳ địa chỉ nào. Nếu không tìm thấy mã nào, một thông báo sẽ cho biết điều đó.

## Ghim

Hình ảnh được ghim là một cửa sổ thông thường có lớp riêng. Hyprland làm nổi và ghim nó, vì vậy các phím tắt cửa sổ thông thường cũng hoạt động với nó.

Trong cửa sổ đã ghim:

| Phím | Hành động |
| --- | --- |
| Các phím mũi tên | Di chuyển hình ảnh |
| `+` hoặc `-` | Phóng to hoặc thu nhỏ |
| `C` | Sao chép hình ảnh |
| `E` | Chú thích hình ảnh |
| `Esc` hoặc `Q` | Đóng cửa sổ đã ghim |

## Lịch sử

`argvus capture history` liệt kê các hình ảnh và bản ghi từ hai thư mục, mới nhất trước. Bạn có thể mở lịch sử trực tiếp bằng **SHIFT + Print**. Giao diện của nó được đặt trong Trung tâm điều khiển → Diện mạo → Kiểu ứng dụng → Giao diện ứng dụng → **ARGVUS Capture**.

- **Đồ họa** mở một cửa sổ.
- **Terminal** (mặc định) mở một cửa sổ terminal.

Lịch sử chỉ liệt kê hình ảnh và bản ghi nằm trực tiếp trong hai thư mục chụp. Thư mục con và các thư mục khác không được liệt kê. Nếu bạn đổi thư mục trong Tùy chọn, các tệp cũ vẫn còn trên đĩa nhưng không còn hiển thị trong lịch sử.

Các phím giống nhau trong cả hai giao diện:

| Phím | Hành động | Áp dụng cho |
| --- | --- | --- |
| `1` | Hiển thị tất cả | Tất cả |
| `2` | Chỉ hiển thị hình ảnh | Tất cả |
| `3` | Chỉ hiển thị bản ghi | Tất cả |
| `/` | Tìm theo tên hoặc ngày (chỉ ngày, `YYYY-MM-DD`) | Tất cả |
| `N` | Chụp mới; lịch sử đóng trước | Tất cả |
| `Enter` | Mở tệp bằng ứng dụng mặc định | Hình ảnh và bản ghi |
| `F` | Mở thư mục của nó | Hình ảnh và bản ghi |
| `C` | Sao chép hình ảnh | Chỉ hình ảnh |
| `E` | Chú thích hình ảnh | Chỉ hình ảnh |
| `P` | Ghim hình ảnh lên màn hình | Chỉ hình ảnh |
| `Delete` | Chuyển tệp vào thùng rác, sau khi xác nhận | Hình ảnh và bản ghi |
| `Esc` | Xóa tìm kiếm trước; nhấn lần nữa để đóng lịch sử | Tất cả |

- Tìm kiếm yêu cầu mọi từ đều khớp. Phím mũi tên đưa bạn về danh sách và giữ nguyên tìm kiếm.
- `Enter` mở hình ảnh bằng ứng dụng mặc định cho hình ảnh, và mở bản ghi bằng ứng dụng mặc định cho video. Các ứng dụng này được đặt trong Trung tâm điều khiển → Ứng dụng mặc định.
- Trong terminal, lịch sử vẫn mở sau khi nhấn `Enter` hoặc `F`. Ứng dụng mở như một cửa sổ nổi phía trước nó. Giao diện đồ họa nằm trên mọi cửa sổ, nên nó đóng khi một tệp được mở.
- Chuột có thể nhấp vào bộ lọc, ô tìm kiếm và gợi ý phím. Trong terminal, một lần nhấp chọn một dòng, nhấp vào dòng đã chọn sẽ mở nó, và con lăn chuột di chuyển lựa chọn. Trong giao diện đồ họa, nhấp đúp mở tệp.

`C`, `E` và `P` không làm gì với bản ghi, và lịch sử hiển thị một thông báo. **Delete** yêu cầu xác nhận trong cả hai giao diện. Trong cửa sổ, **Esc** hủy xác nhận trước. Trong terminal, các phím mũi tên, `Page Up`, `Page Down`, `Home` và `End` di chuyển qua danh sách.

## Tùy chọn

Tùy chọn nằm trong **Trung tâm điều khiển → Công cụ và chẩn đoán → Capture**, hoặc chạy `argvus control-center capture`. Trang có hai nhóm: **Hình ảnh** và **Bản ghi**. Mỗi thay đổi được lưu ngay. Chúng được lưu trong cấu hình tại `/extensions/capture`.

| Nhãn trên trang | Khóa đã lưu | Mặc định | Lựa chọn (giá trị đã lưu) |
| --- | --- | --- | --- |
| Sau khi chọn một vùng | `region_action` | Chú thích | Chú thích (`annotate`), Lưu và sao chép (`save`), Sao chép (`copy`), Chờ phím thao tác (`ask`) |
| Hiện con trỏ trong hình ảnh | `show_cursor` | Tắt | Bật (`true`), Tắt (`false`) |
| Độ trễ | `delay` | Không trễ | Không trễ (`0`), 3, 5 hoặc 10 giây (`3`, `5`, `10`) |
| Thư mục hình ảnh | `image_directory` | Thư mục Pictures → `Screenshots` | Đường dẫn tuyệt đối hoặc `~/...` |
| Tốc độ khung hình | `video_fps` | 60 | `30`, `60` |
| Định dạng tệp | `video_format` | MKV | `mkv`, `mp4` |
| Ghi âm thanh hệ thống | `system_audio` | Bật | `true`, `false` |
| Ghi micrô | `microphone` | Khi micrô không bị tắt tiếng | Khi micrô không bị tắt tiếng (`auto`), Luôn luôn (`on`), Không bao giờ (`off`) |
| Thư mục bản ghi | `video_directory` | Thư mục Videos → `Screen recordings` | Đường dẫn tuyệt đối hoặc `~/...` |

- **Khi micrô không bị tắt tiếng** ghi micrô khi có thiết bị nhập mặc định và nó không bị tắt tiếng. **Luôn luôn** ghi micrô khi có thiết bị nhập mặc định. **Không bao giờ** không ghi micrô.
- Tùy chọn thư mục để trống hoặc là đường dẫn tương đối sẽ bị bỏ qua, và thư mục mặc định được dùng.
- Giá trị không hợp lệ sẽ quay về mặc định. Các tùy chọn khác vẫn áp dụng.
- Tùy chọn thư mục chỉ thay đổi nơi các tệp mới được lưu. Các tệp hiện có không được di chuyển.

## Tệp và thư mục

Khi không chọn thư mục, tệp được lưu vào các thư mục người dùng XDG:

| Loại | Thư mục (tên tiếng Anh) | Tên tệp |
| --- | --- | --- |
| Hình ảnh | `Pictures/Screenshots` | `Screenshot 2026-12-26_13-00-00.png` |
| Hình ảnh đã chú thích | Cùng thư mục | `Screenshot 2026-12-26_13-00-00 - annotated.png` |
| Bản ghi | `Videos/Screen recordings` | `Screen recording 2026-12-26_13-00-00.mkv` (hoặc `.mp4`) |

- Tên thư mục lấy từ bản dịch và được hiển thị ở đây bằng tiếng Anh. Khi một thư mục chưa tồn tại, nó sẽ được tạo.
- Một tệp không bao giờ bị thay thế. Tên đã dùng sẽ có số, ví dụ `Screenshot 2026-12-26_13-00-00 (2).png`.
- Tệp chỉ xuất hiện khi đã hoàn tất.
- Trạng thái ghi được giữ trong bộ nhớ đệm tại `$XDG_CACHE_HOME/argvus/hypr` (hoặc `~/.cache/argvus/hypr`). Thanh tác vụ đọc nó. Không chỉnh sửa các tệp này.

## Tương thích với hypr-screenshot

`argvus hypr-screenshot` vẫn hoạt động. Nó gọi `argvus capture`:

| Tùy chọn cũ | Bây giờ |
| --- | --- |
| `--image-region` | `argvus capture image region` |
| `--image-window` | `argvus capture image window` |
| `--image-full` | `argvus capture image monitor` |
| `--video-full` | `argvus capture video toggle` |
| `--video-full-stop` | `argvus capture video stop` |
| `--video-full-status` | `argvus capture video status` |
| `status --taskbar --follow` | `argvus capture video status --taskbar --follow` |

Một bản sao của `hypr-screenshot.sh` trong cấu hình người dùng của bạn chỉ thay thế tuyến này. Các phím tắt mặc định và thanh tác vụ không dùng bản sao đó. Chúng gọi trực tiếp `argvus capture`.

## Gói

ARGVUS Capture dùng các chương trình sau:

- `grim` chụp hình ảnh.
- `satty` chỉnh sửa chú thích.
- `gpu-screen-recorder` ghi màn hình.
- `wl-clipboard` (`wl-copy`) điền vào bộ nhớ tạm.
- `xdg-user-dirs` cung cấp các thư mục cho hình ảnh và bản ghi.
- `libnotify` (`notify-send`) hiển thị thông báo.
- `libpulse` (`pactl`) kiểm tra micrô.

Gói `argvus` phụ thuộc vào `grim`, `satty`, `gpu-screen-recorder`, `xdg-user-dirs`, `libnotify` và `libpulse`. Gói `argvus-desktop` phụ thuộc vào `wl-clipboard`. `argvus-assistive-tools` là tùy chọn và chỉ cần để đọc văn bản.

## Khắc phục sự cố

- **Lớp phủ không mở, hoặc hiển thị lỗi về layer shell.** ARGVUS Capture cần một compositor hỗ trợ layer-shell. Hyprland cung cấp điều này.
- **Không chụp được hình ảnh.** Kiểm tra xem `grim` đã được cài đặt và Hyprland đang chạy.
- **Chú thích không làm gì cả.** Kiểm tra xem `satty` đã được cài đặt.
- **Đọc văn bản yêu cầu cài argvus-assistive-tools.** Cài gói tùy chọn và một ngôn ngữ Tesseract. Sau đó chạy `argvus ocr languages` để liệt kê các ngôn ngữ đã cài.
- **Bản ghi không bắt đầu.** Bộ ghi phải mở tệp của nó trong vòng 10 giây. Nếu màn hình do bộ xử lý vẽ (kết xuất bằng phần mềm, ví dụ `llvmpipe`), ARGVUS sẽ báo rằng bản ghi cần GPU. Điều này thường gặp ở máy ảo không có tăng tốc 3D: hãy bật tăng tốc 3D trong cài đặt của máy ảo. Kiểm tra xem `gpu-screen-recorder` đã được cài đặt và chạy `argvus capture video status` để xem trạng thái.
- **Bản ghi báo rằng nó chưa được lưu.** Kiểm tra dung lượng trống của thư mục. Dừng một bản ghi dài có thể mất tới hai phút.
- **Micrô không được ghi.** Kiểm tra **Ghi micrô** trong Tùy chọn. Với **Khi micrô không bị tắt tiếng**, thiết bị nhập mặc định phải tồn tại và không bị tắt tiếng. Kiểm tra chú thích trên thanh tác vụ.
- **Hình ảnh đã ghim không đóng.** Nhấp vào cửa sổ đã ghim và nhấn **Esc** hoặc **Q**.
- **Một tùy chọn không có tác dụng.** Giá trị có thể không hợp lệ. Giá trị không hợp lệ sẽ quay về mặc định. Đặt lại tùy chọn trong Trung tâm điều khiển.

## Liên quan

- [Phím tắt](/docs/argvus-hyprland/keyboard-shortcuts/)
- [Thanh tác vụ](/docs/argvus-shell/taskbar/)
- [Dòng lệnh](/docs/reference/command-line/)
- [Trung tâm điều khiển](/docs/components/argvus-control-center/)
