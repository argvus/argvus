# ARGVUS Ferret

ARGVUS Ferret hỗ trợ trò chuyện cục bộ với mô hình GGUF và Ollama. Hãy cài gói tùy chọn `argvus-ai` để ứng dụng xuất hiện trong trình khởi chạy và menu AI.

```bash
argvus ferret
argvus ferret --workspace /path/to/project
```

```text
/models
```

`Enter` gửi · `Shift+Enter` xuống dòng · `F2` Cảnh báo · `?` phím tắt · `← / /resume` hội thoại.

Mỗi lần mở ứng dụng sẽ bắt đầu cuộc trò chuyện mới. Dùng `/sessions` để tiếp tục cuộc trò chuyện cũ. Nhấn Enter để xác nhận đổi thư mục hoặc Esc để hủy.

- Thư mục làm việc — `/cd ../` · `!pwd`
- Xóa cuộc trò chuyện — `/sessions` → `Ctrl+D` → `Ctrl+D`
- Lịch sử nhập — `↑` / `↓`
- Xóa / Thoát — `Ctrl+C` / `Ctrl+C Ctrl+C`
- `.agents/skills/example/SKILL.md` → `$example`

Nhập `/` để lọc lệnh và nhấn Tab để hoàn thành. Các lệnh như `!pwd` chạy trong shell cục bộ. Đầu ra (tối đa 32 KiB) được lưu vào cuộc trò chuyện và gửi cho mô hình cùng tin nhắn tiếp theo. Nhấn Esc để ngắt.

Văn bản tự xuống dòng và ô nhập mở rộng tối đa sáu dòng. Khi lập kế hoạch, Plan mode xuất hiện cạnh cảnh báo. Nhấn Shift+Tab để đổi chế độ.

`?` → `Ctrl+T` · `F3` · `PgUp` / `PgDn` · `@path/to/file` · `Alt+M` (`/models`)

Danh sách mô hình mở ở phía dưới. Dấu chấm đánh dấu mô hình hiện tại. Cột thứ hai hiển thị siêu dữ liệu GGUF hoặc thông tin Ollama nếu có.

Đầu ra lệnh được thu gọn. Nhấn Ctrl+T để mở rộng. Gợi ý kỹ năng dùng AGENTS.md và thư mục kỹ năng của dự án.

Cuộc trò chuyện hiển thị Markdown đã định dạng và tô màu cú pháp cho các khối mã được nhận diện. `Ctrl+O` sao chép Markdown gốc, bao gồm dấu phân cách khối mã và tên ngôn ngữ.

Plan có thể đọc tệp dự án. F6 thực hiện kế hoạch trong Build để tạo và sửa tệp. Ctrl+T hiển thị kết quả.

Xóa tệp / Ghi đè tệp đã thay đổi → `F6` Cho phép · `F7` Từ chối.

`/sessions` · Chi tiết phiên · ↑/↓ · Enter · Esc · n · Ctrl+D ×2.

`F2` — Cảnh báo. k Giữ · Esc Bỏ · Ctrl+O Sao chép.

`/permissions` — Quyền

- **Hỏi** — Xác nhận truy cập mạng và bên ngoài.
- **Tự động** — Cho phép một truy vấn mạng định sẵn.
- **Toàn quyền** — Chạy công cụ Build không cần xác nhận.
- **Chỉ đọc** — Xác nhận thay đổi tệp.

Khi sửa tệp, Ferret chỉ hiển thị thao tác và đường dẫn tệp.

## Phiên và cấu hình

Phiên mới mở ở chế độ Build. Plan đọc tệp và trình bày kế hoạch bằng Markdown.

- Phiên (SQLite) — `$XDG_DATA_HOME/argvus/ferret/history.sqlite3` (`~/.local/share/argvus/ferret/history.sqlite3`).
- Mô hình được quản lý — `$XDG_DATA_HOME/argvus/ferret/models/`.
- Cấu hình ARGVUS dùng chung — `~/.config/argvus/config/extensions.json` → `ferret.default_model`, `ferret.model_directory`, `ferret.inference`.

`$XDG_DATA_HOME/argvus/prompt` → `$XDG_DATA_HOME/argvus/ferret`.
