---
title: Máy tính ARGVUS
description: Cơ bản · Khoa học · Lập trình · Tài chính · Chuyển đổi đơn vị
---

# Máy tính ARGVUS

`argvus calculator` · `SUPER + C` · launcher: **ARGVUS Calculator**

Chọn hồ sơ trong Cài đặt → Hồ sơ bằng ↑/↓ và Enter hoặc nhấp vào hàng. Hồ sơ và tùy chọn được lưu ngay và khôi phục khi mở lại. Mỗi hồ sơ giữ biểu thức riêng trong phiên. Enter hoặc = thay biểu thức bằng kết quả, không chọn văn bản và đặt con trỏ ở cuối.

Lãi suất là phần trăm mỗi kỳ; dùng cùng kỳ cho lãi suất, số kỳ và khoản trả. Khoản trả vào cuối kỳ; hỗ trợ lãi suất bằng không. Lãi đơn và lãi kép trả tổng tích lũy. Chuyển đổi ngoại tuyến, không có tiền tệ. Lịch sử giữ 100 bản ghi cùng hồ sơ, tùy chọn và đầu vào tài chính; chọn kết quả khôi phục ngữ cảnh. Xóa lịch sử cũng xóa nội dung tệp đã lưu.

## Thiết lập

- `s Thiết lập` → **Hồ sơ** → Cơ bản / Khoa học / Lập trình / Tài chính / Chuyển đổi đơn vị.
- ↑ / ↓ · Enter · Escape / ←.
- **Sao chép kết quả** · **Lịch sử** · **Xóa lịch sử**.
- **Cơ bản**: 370 × 420; **Khoa học**: 440 × 640.
- **Lập trình**: 520 × 640; **Tài chính**: 440 × 640; **Chuyển đổi đơn vị**: 440 × 520.

## Cơ bản / Khoa học

`+ - * / %` · `50% = 0.5` · `1.5 = 1,5` · `2+2` → Enter → `4` → `+2` → Enter → `6`.

`sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `sqrt`, `log`, `ln`, `exp`, `pi`, `e`, `^`, `(`, `)`.

**Đơn vị góc**: Độ / Radian. `-2^2 = -4`; `2^3^2 = 512`; `2*pi`.

IEEE 754 / f64 · 15 chữ số có nghĩa · 4096 byte · 64 mức phân tích.

## Lập trình

Mặc định: thập phân, 64 bit có dấu. Số học quay vòng theo độ dài từ; dịch phải có dấu mở rộng dấu. Phép chia số nguyên cắt về không. Chia cho không và dịch ngoài [0, bits) là lỗi. Số không có tiền tố dùng cơ số đã chọn. Đổi cơ số chuyển biểu thức hợp lệ; đổi độ dài hoặc dấu diễn giải lại cùng mẫu bit.

- **Cơ số**: 2 / 8 / 10 / 16; **Độ dài từ (bit)**: 8 / 16 / 32 / 64.
- **Có dấu** / **Không dấu** · `0b1010`, `0o12`, `0xA`.
- `+ - * / %`, `AND OR XOR NOT`, `<< >>`, `& | ^ ~`, `(`, `)`.
- `9007199254740993+2 = 9007199254740995`; `0xFF AND 0b1010 = 10` (base 10).
- 8-bit: `255+1 = 0`; `NOT 0 = -1` (Có dấu); `-7/2 = -3`.

## Tài chính

Lãi đơn · Lãi kép · Khoản trả cố định · Giá trị hiện tại · Giá trị tương lai · Thay đổi phần trăm.

- `P`: Vốn ban đầu; `FV`: Số tiền tương lai; `A`: Khoản trả mỗi kỳ.
- `r`: Lãi suất mỗi kỳ (%) / 100; `n`: Số kỳ.
- `G=(1+r)^n`; `H=(G-1)/r` (`r=0`: `H=n`).
- Lãi đơn: `P*(1+r*n)`; Lãi kép: `P*G`.
- Khoản trả cố định: `P*G/H`; Giá trị hiện tại: `(FV+A*H)/G`; Giá trị tương lai: `P*G+A*H`.
- Thay đổi phần trăm: `(Số tiền cuối - Số tiền ban đầu) / Số tiền ban đầu * 100`.

## Chuyển đổi đơn vị

Độ dài · Khối lượng · Nhiệt độ · Diện tích · Thể tích · Thời gian · Tốc độ · Lưu trữ dữ liệu.

**Từ** / **Sang**: Thiết lập · `1500 m → 1.5 km` · `32 °F → 0 °C` · `K ≥ 0`.

`1 B = 8 bit`; `1 kB = 1000 B`; `1 KiB = 1024 B`; `US gal = 3.785411784 L`.

## Lịch sử

100 · Hồ sơ + `context` · `Xóa lịch sử`.

`$XDG_DATA_HOME/argvus/calculator/history.json` (→ `~/.local/share/argvus/calculator/history.json`).

`$XDG_CONFIG_HOME/argvus/calculator/settings.json` (→ `~/.config/argvus/calculator/settings.json`).

`{"scientific":true}` → `{"profile":"scientific"}`; `{"scientific":false}` → `{"profile":"basic"}`.

`.desktop`: `/usr/share/applications/argvus-calculator.desktop` · `Name=ARGVUS Calculator` · `Exec=argvus calculator`.

Văn bản ứng dụng theo Applications Font trong Control Center → Appearance → Desktop Style → Fonts. GTK kế thừa gtk-font-name, giữ kích thước số và tiêu đề. Trình khởi chạy đọc apps_family được tạo và theo dõi thay đổi.

Tiêu đề kết hợp huy hiệu ARGVUS màu nhấn với tên ứng dụng. Chân trang s Settings có thể nhấp nằm trên dải toàn chiều rộng với nền chủ đề riêng, theo phong cách Control Center.

### ARGVUS Calculator (TUI)

```sh
argvus calculator --tui
argvus calculator --gui
```

- Tiêu đề: huy hiệu ARGVUS và **Máy tính ARGVUS**; hồ sơ đang hoạt động hiển thị bên phải dạng `[ Profile ]`.
- Khung **Biểu thức**: kết quả căn phải ở dòng cuối. Bên trái dòng đó là tóm tắt hồ sơ (độ/radian; cơ số, kích thước từ và có dấu/không dấu; phép toán tài chính; danh mục và đơn vị chuyển đổi) hoặc thông báo trạng thái/lỗi. Ở chế độ Tài chính, tiêu đề khung là nhãn số tiền gốc/số tiền và các trường tài chính được liệt kê dưới biểu thức.
- Bàn phím 4 cột. Khối số (`( ) ^ AC`, `7 8 9 ÷`, `4 5 6 ×`, `1 2 3 −`, `0 . % +`) dùng chung cho mọi hồ sơ. Khoa học thêm phía trên `sin cos tan sqrt` và `log ln π e`; Lập trình thêm `A B C D`, `E F << >>` và `AND OR XOR NOT`.
- `÷ × −` chèn lần lượt `/ * -`; `AC` xóa trường đang hoạt động và kết quả. Ở Lập trình, dấu thập phân và các chữ số ngoài cơ số đã chọn bị làm mờ và không có tác dụng.
- **= Tính** là nút rộng toàn bộ dưới bàn phím. Cột **Lịch sử** bên phải liệt kê kết quả gần đây (`biểu thức = kết quả`) cùng nút **Xóa lịch sử**.
- `Tab` / `Shift+Tab` di chuyển tiêu điểm giữa các trường nhập, bàn phím, Tính và Xóa lịch sử. Phím mũi tên di chuyển trên bàn phím: ↓ từ hàng cuối xuống Tính, ↑ từ hàng đầu quay lại các trường. ↑/↓ cũng di chuyển giữa các trường tài chính.
- `Enter` tính toán trong trường hoặc kích hoạt phím/nút đang có tiêu điểm. Gõ khi nút đang có tiêu điểm sẽ quay lại trường đang hoạt động. `Ctrl+C` sao chép kết quả; dán chèn vào trường đang hoạt động.
- Chuột: nhấn chuột trái để bấm một phím bàn phím, Tính hoặc Xóa lịch sử; nhấp vào trường sẽ đặt tiêu điểm vào trường đó.
- Xóa lịch sử (nút hoặc `Del` ở trang Lịch sử) yêu cầu xác nhận: `Enter` xác nhận, `Esc` hủy.
- `F2` mở Cài đặt (hồ sơ và tùy chọn hồ sơ). `F3` mở trang Lịch sử (`Enter` dùng lại một mục cùng hồ sơ của nó, `Del` xóa). `Esc` quay lại máy tính hoặc đóng ứng dụng.
- Cửa sổ hẹp (phần nội dung dưới 76 cột) ẩn cột Lịch sử; F3 vẫn hoạt động. Cửa sổ thấp thu gọn phím còn một dòng; cửa sổ quá nhỏ hiển thị thông báo.
