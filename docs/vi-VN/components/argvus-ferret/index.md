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

Văn bản tự xuống dòng và ô nhập mở rộng tối đa sáu dòng. Chế độ hiện tại (Chat, Plan hoặc Build) hiển thị cạnh cảnh báo. Shift+Tab chuyển lần lượt giữa các chế độ, còn `/chat`, `/plan` và `/build` chọn trực tiếp một chế độ.

`?` → `Ctrl+T` · `F3` · `PgUp` / `PgDn` · `@path/to/file` · `Alt+M` (`/models`)

Danh sách mô hình mở ở phía dưới. Dấu chấm đánh dấu mô hình hiện tại. Cột thứ hai hiển thị siêu dữ liệu GGUF hoặc thông tin Ollama nếu có.

Đầu ra lệnh được thu gọn. Nhấn Ctrl+T để mở rộng. Gợi ý kỹ năng dùng AGENTS.md và thư mục kỹ năng của dự án.

Cuộc trò chuyện hiển thị Markdown đã định dạng và tô màu cú pháp cho các khối mã được nhận diện. Dấu phân cách khối mã và ký hiệu tiêu đề vẫn hiển thị. `Ctrl+O` sao chép Markdown gốc, bao gồm dấu phân cách khối mã và tên ngôn ngữ.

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

Cuộc trò chuyện mới mở ở chế độ Chat. Giống `llama-cli` và `ollama run`, Chat chỉ gửi tin nhắn của bạn và các giá trị bạn đã đặt, không kèm công cụ hay chỉ dẫn của Ferret. Plan đọc tệp và trình bày kế hoạch bằng Markdown, còn Build có thể sửa tệp. Mỗi cuộc trò chuyện giữ chế độ riêng; các cuộc trò chuyện cũ mở ở Chat. `/regen` tạo lại câu trả lời cuối và `/clear` bắt đầu cuộc trò chuyện mới.

- Phiên (SQLite) — `$XDG_DATA_HOME/argvus/ferret/history.sqlite3` (`~/.local/share/argvus/ferret/history.sqlite3`).
- Mô hình được quản lý — `$XDG_DATA_HOME/argvus/ferret/models/`.
- Cấu hình ARGVUS dùng chung — `~/.config/argvus/config/extensions.json` → `ferret.default_model`, `ferret.model_directory`, `ferret.inference`, `ferret.models`.

`$XDG_DATA_HOME/argvus/prompt` → `$XDG_DATA_HOME/argvus/ferret`.

## Cài đặt suy luận

`Alt+S`, `/settings` hoặc `/set` không có đối số sẽ mở màn hình cài đặt. Giá trị bạn không đặt sẽ dùng mặc định của mô hình và runtime, giống `llama-cli` và `ollama run`. Ferret chỉ đặt ngữ cảnh, mặc định là 4096 token.

- `/set -c=2048 -t=4 -ngl=4 --temp=0.7` đặt giá trị bằng cờ của llama.cpp hoặc tên dài như `context=2048`. `/set reset --temp` và `/set reset all` xóa chúng. Với mô hình Ollama, `-c`, `-t` và `-ngl` lần lượt đặt `num_ctx`, `num_thread` và `num_gpu`.
- Màn hình hiển thị từng giá trị, cờ và nguồn của nó. `Tab` chuyển giữa giá trị chung và giá trị của mô hình hiện tại. `Ctrl+S` lưu và `Ctrl+O` sao chép lệnh `llama-server` tương đương hoặc tùy chọn Ollama.
- Đổi một giá trị khởi chạy sẽ khởi động lại `llama-server` ở tin nhắn tiếp theo. `extra_args` chuyển thêm cờ khác cho `llama-server`, trừ các cờ mở mạng hoặc thay mô hình.
- Sau mỗi câu trả lời, dòng trạng thái hiển thị `[ Prompt: … t/s | Generation: … t/s ]` và ngữ cảnh đang dùng.
- Dạng theo vị trí `/set Vulkan0 3 4 2048 0.7 512 0.95 40 1.1 -` vẫn hoạt động nhưng đã lỗi thời. Cài đặt đã lưu được chuyển đổi ở lần khởi chạy kế tiếp và giá trị mặc định không còn được gửi.
