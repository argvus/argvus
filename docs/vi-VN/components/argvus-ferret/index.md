# ARGVUS Ferret

Khi ARGVUS Ferret có trong `argvus-ai`, ứng dụng xuất hiện đầu tiên trong menu tác nhân AI.

ARGVUS Ferret là ứng dụng trò chuyện trong terminal dành cho mô hình ngôn ngữ cục bộ. Ứng dụng chạy mô hình GGUF bằng llama.cpp và các mô hình đã cài trong Ollama. Quá trình suy luận diễn ra hoàn toàn trên máy của bạn: Ferret chỉ giao tiếp với runtime qua giao diện loopback và từ chối các mô hình đám mây của Ollama.

```bash
argvus ferret
argvus ferret --workspace /path/to/project
argvus ferret --help
argvus ferret -p "Xem xét các thay đổi chưa commit" --agent reviewer --permission read-only
```

`--workspace` mở Ferret với một thư mục dự án mà Plan và Build có thể đọc và sửa. Khi được mở bên ngoài terminal, chẳng hạn từ trình khởi chạy, Ferret sẽ mở trong một cửa sổ terminal.

## Gói

| Gói | Bắt buộc | Cung cấp |
|---|---|---|
| `argvus` | Có | Lệnh `argvus ferret`. Phụ thuộc vào `llama-cpp`, `ollama` 0.40 trở lên và `bubblewrap`. |
| `argvus-ai` | Có | Bật Ferret và thêm vào trình khởi chạy cùng menu AI. Thiếu gói này, `argvus ferret` sẽ dừng và hướng dẫn cách cài. |
| `llama-cpp` | Có | `llama-server` để chạy mô hình GGUF, và `llama-cli`. |
| `ggml` | Có | Thư viện tensor của llama.cpp cùng backend CPU. Được cài cùng `llama-cpp`. |
| `ollama` | Có | Runtime Ollama và lệnh `ollama`. |
| `bubblewrap` | Có | Sandbox cho các lệnh do Build chạy. |

```bash
sudo pacman -S --needed argvus-ai llama-cpp ollama
```

Không có backend GPU, cả hai runtime đều chạy trên CPU. Gỡ `argvus-ai` vẫn giữ lại các cuộc trò chuyện và mô hình.

## Tăng tốc bằng GPU

### llama.cpp với Vulkan

Vulkan hoạt động với GPU AMD, Intel và NVIDIA. Hãy cài backend Vulkan của llama.cpp, trình nạp Vulkan và driver cho GPU của bạn.

| Gói | Mục đích |
|---|---|
| `ggml-vulkan` | Backend Vulkan của llama.cpp. Phụ thuộc vào `ggml` và `vulkan-icd-loader`. |
| `vulkan-icd-loader` | Trình nạp Vulkan, dùng để tìm các driver Vulkan đã cài. |
| `vulkan-radeon` | Driver Vulkan cho GPU AMD. |
| `vulkan-intel` | Driver Vulkan cho GPU Intel. |
| `nvidia-utils` | Driver Vulkan cho GPU NVIDIA dùng driver độc quyền. |
| `vulkan-nouveau` | Driver Vulkan cho GPU NVIDIA dùng driver mở Nouveau. |
| `vulkan-tools` | Tùy chọn. Cung cấp `vulkaninfo` để kiểm tra driver. |

```bash
sudo pacman -S --needed ggml-vulkan vulkan-icd-loader vulkan-radeon   # AMD
sudo pacman -S --needed ggml-vulkan vulkan-icd-loader vulkan-intel    # Intel
sudo pacman -S --needed ggml-vulkan vulkan-icd-loader nvidia-utils    # NVIDIA
```

Kiểm tra GPU đã được nhận diện:

```bash
vulkaninfo --summary
llama-server --list-devices
```

```text
Available devices:
  Vulkan0: NVIDIA GeForce GTX 750 Ti (2294 MiB, 1030 MiB free)
```

Trong Ferret, `/devices` hiển thị cùng danh sách đó, phiên bản llama.cpp và Ollama, cùng bộ nhớ hệ thống. Chọn thiết bị và số lớp của mô hình đặt lên thiết bị đó:

```text
/set --device=Vulkan0 -ngl=all
```

Nếu mô hình không vừa bộ nhớ video, hãy dùng ít lớp hơn, chẳng hạn `-ngl=20`. Các lớp còn lại chạy trên CPU. `--device=none` chỉ dùng CPU. Nếu không đặt thiết bị, llama.cpp sẽ tự chọn; khi đó nếu `llama-server` không khởi động được, Ferret sẽ gợi ý `--device=none` hoặc một thiết bị cụ thể.

`ggml` còn liệt kê các backend tùy chọn khác: `ggml-cuda` (NVIDIA CUDA), `ggml-hip` (AMD ROCm), `ggml-blas` (BLAS trên CPU) và `ggml-openvino` (OpenVINO).

### Ollama

`ollama-vulkan` bổ sung tăng tốc Vulkan cho Ollama. Gói này phụ thuộc vào `ollama` và `vulkan-icd-loader`, và dùng cùng các driver nêu trên. Arch Linux còn cung cấp `ollama-cuda` cho NVIDIA CUDA và `ollama-rocm` cho AMD ROCm.

```bash
sudo pacman -S --needed ollama-vulkan
```

Ferret dùng dịch vụ Ollama tại `127.0.0.1:11434`. Nếu dịch vụ chưa chạy, Ferret khởi động `ollama serve` với mô hình đám mây bị tắt và mỗi lần chỉ nạp một mô hình, rồi dừng nó khi thoát. Để Ollama luôn chạy, hãy bật dịch vụ bằng `sudo systemctl enable --now ollama`. Ollama tự quyết định số lớp đặt lên GPU; `/set -ngl=N` đặt `num_gpu` cho mô hình Ollama.

### Ví dụ: GTX 750 Ti

Với GTX 750 Ti (2 GiB) và Qwen2.5 3B Q4_K_M, hãy dùng `Vulkan0`, 3 lớp trên GPU, 4 luồng, ngữ cảnh 2048 và nhiệt độ 0,7:

```text
/set --device=Vulkan0 -ngl=3 -t=4 -c=2048 --temp=0.7
```

Cùng các giá trị đó trong llama.cpp là `llama-cli -m model.gguf --device Vulkan0 -ngl 3 -t 4 -c 2048 --temp 0.7`. Với cùng giá trị, tốc độ mà Ferret báo cáo khớp với `llama-cli`.

## Lấy mô hình

Tải mô hình GGUF từ Hugging Face bằng llama.cpp. Tùy chọn `-hf` tải kho lưu trữ và bản lượng tử hóa vào bộ nhớ đệm của llama.cpp trong lần dùng đầu tiên:

```bash
llama-cli -hf bartowski/Qwen2.5-1.5B-Instruct-GGUF:Q4_K_M
```

Tải mô hình Ollama:

```bash
ollama pull qwen2.5-coder:1.5b
```

`/model` hoặc `Alt+M` mở bộ chọn mô hình. Danh sách gồm:

- các tệp GGUF trong thư mục mô hình, mặc định là `$XDG_DATA_HOME/argvus/ferret/models/` (đổi bằng `/storage`);
- các tệp GGUF trong `~/.cache/huggingface/hub`, `~/.cache/llama.cpp` và `$HF_HUB_CACHE` hoặc `$HF_HOME/hub`;
- các tệp GGUF đã thêm bằng `/import`;
- các mô hình của Ollama đang chạy.

Mô hình GGUF bị chia phần chỉ xuất hiện một lần, theo phần đầu tiên, và chỉ khi đủ mọi phần. Dấu chấm đánh dấu mô hình hiện tại. Cột thứ hai hiển thị mô tả GGUF hoặc thông tin Ollama. Gõ để lọc; Enter để chọn và Esc để đóng. Bạn cũng có thể nhập đường dẫn tuyệt đối của tệp GGUF hoặc tên mô hình Ollama. Ferret chỉ dùng mô hình Ollama cục bộ: tên kết thúc bằng `:cloud` hoặc `-cloud` sẽ bị từ chối.

## Chế độ

| Chế độ | Hành vi |
|---|---|
| Chat | Mặc định. Giống `llama-cli` và `ollama run`, chỉ gửi tin nhắn của bạn và các giá trị bạn đã đặt, không kèm công cụ hay chỉ dẫn của Ferret. |
| Plan | Liệt kê, tìm kiếm và đọc tệp dự án rồi trả lời bằng kế hoạch Markdown. Lệnh `!` bị chặn. |
| Build | Tạo và sửa tệp, chạy lệnh theo mức quyền. |

Chân trang hiển thị chế độ hiện tại. Shift+Tab chuyển lần lượt giữa các chế độ, còn `/chat`, `/plan` và `/build` chọn trực tiếp một chế độ. Mỗi cuộc trò chuyện giữ chế độ riêng; các cuộc trò chuyện cũ mở ở Chat. Sau khi có kế hoạch, F6 thực hiện kế hoạch trong Build và F7 tiếp tục lập kế hoạch. Trong Plan và Build, một tác tử trả lời, như mô tả trong phần Tác tử.

Ở lượt Plan hoặc Build đầu tiên với một mô hình trong phiên, Ferret kiểm tra kích thước mô hình: số tham số trong siêu dữ liệu GGUF (`general.parameter_count` hoặc `general.size_label`), kích thước tham số mà Ollama báo cáo, hoặc kích thước trong tên mô hình như `3B`. Mô hình có ít hơn 7 tỷ tham số hiển thị cảnh báo, mỗi mô hình một lần trong phiên, rằng nó có thể lỗi với các công cụ tệp của Plan và Build và chế độ Chat (Shift+Tab hoặc `/chat`) phù hợp nhất với nó. Plan và Build vẫn khả dụng. Ở chế độ headless, cảnh báo được ghi vào đầu ra lỗi chuẩn như các cảnh báo khác.

### Công cụ

Mô hình làm việc với dự án qua các công cụ sau. Plan có bốn công cụ đầu và `delegate`.

| Công cụ | Chức năng |
|---|---|
| `read` | Đọc tệp văn bản thành các dòng đánh số, mỗi lần 400 dòng; mô hình yêu cầu các dòng tiếp theo bằng `offset` và `limit`. |
| `grep` | Tìm một biểu thức chính quy trong dự án, một thư mục hoặc một tệp và trả về `đường_dẫn:dòng: nội_dung`, tối đa 200 kết quả. |
| `glob` | Tìm tệp theo mẫu đường dẫn, như `src/**/*.rs`. |
| `list` | Hiển thị thư mục dạng cây, tối đa ba cấp. |
| `edit` | Thay một đoạn văn bản chính xác trong tệp. Mô hình không cần đọc tệp trước. Đoạn văn bản phải xuất hiện đúng một lần, trừ khi mô hình yêu cầu thay mọi lần xuất hiện. Tệp đã thay đổi kể từ khi mô hình đọc sẽ bị từ chối. Tệp rỗng được điền nội dung khi mô hình truyền `old_string` rỗng. |
| `write` | Tạo tệp cùng các thư mục còn thiếu, hoặc thay toàn bộ tệp mà mô hình đã đọc hoặc ghi. Tệp hiện có nhưng rỗng được ghi trực tiếp. Tệp hiện có mà mô hình chưa đọc sẽ bị từ chối: nếu tệp tối đa 2 KiB, nội dung được trả về cho mô hình và lặp lại lệnh gọi sẽ thay thế tệp; tệp dài hơn phải được đọc trước. |
| `delete` | Xóa một tệp. |
| `shell` | Chạy một lệnh, như mô tả trong phần Quyền. |
| `delegate` | Giao một nhiệm vụ cho tác tử khác, như mô tả trong phần Tác tử. |

Các tệp mà Ferret đã tạo hoặc thay đổi bằng `write` hoặc `edit` trong các lượt trước của cùng cuộc trò chuyện được coi là đã đọc, miễn là nội dung trên đĩa không thay đổi, nên mô hình có thể sửa chúng mà không cần đọc lại. `edit` trên một tệp mà mô hình chưa đọc không làm toàn bộ tệp được coi là đã đọc.

`grep` và `glob` bỏ qua các tệp bị loại trừ bởi `.gitignore` và `.ignore` cùng các tệp nhị phân. Không công cụ nào đi theo liên kết tượng trưng hoặc vào `.git`; `list`, `grep` và `glob` cũng bỏ qua `target` và `node_modules`. Mô hình nhận tối đa 16 KiB của mỗi kết quả.

### Công cụ ARGVUS và MCP

Khi `/usr/bin/argvus` được cài, mô hình còn có các công cụ sau:

| Công cụ | Chức năng | Plan |
|---|---|---|
| `argvus__theme_list` | Liệt kê các chủ đề desktop đã cài (`argvus theme list`). | Có |
| `argvus__theme_check` | Kiểm tra một thư mục chủ đề trong dự án (`argvus theme check`). | Có |
| `argvus__diagnostics` | Kiểm tra tệp của các gói, dịch vụ bị lỗi, phiên làm việc và lỗi cấu hình Hyprland (`argvus update verify`). | Có |
| `argvus__theme_apply` | Áp dụng một chủ đề đã cài (`argvus theme apply`). | Không |

Công cụ của máy chủ MCP có tên `mcp__MÁY_CHỦ__CÔNG_CỤ`. Máy chủ chỉ được cấu hình trong cài đặt ARGVUS của bạn, tại `ferret.mcp` trong `~/.config/argvus/config/extensions.json`; dự án không thể thêm máy chủ:

```json
{
  "ferret": {
    "mcp": {
      "files": { "command": "mcp-server-filesystem", "args": ["/home/me/notes"], "env": {}, "enabled": true }
    }
  }
}
```

Ferret khởi động các máy chủ được bật ở lượt Plan hoặc Build đầu tiên và giao tiếp với chúng qua đầu vào và đầu ra chuẩn. Tên máy chủ có thể chứa chữ cái, chữ số và `-`. Khi cấu hình thay đổi, các máy chủ khởi động lại; máy chủ không khởi động được sẽ được báo trong một cảnh báo và bị bỏ qua. Các công cụ mà máy chủ đánh dấu là chỉ đọc chạy không cần xác nhận, kể cả trong Plan. Các công cụ MCP khác và `argvus__theme_apply` hoạt động ngoài sandbox: chỉ có trong Build và cần xác nhận, trừ khi quyền là Toàn quyền.

Trong trường `tools` của tác tử dự án, tên kết thúc bằng `__`, như `mcp__files__` hoặc `argvus__`, cho phép mọi công cụ bắt đầu bằng tên đó.

### Hook của dự án

Trong dự án có `AGENTS.md`, `.agents/hooks.json` liệt kê các lệnh chạy xung quanh lời gọi công cụ:

```json
{
  "post_edit": ["cargo fmt -- {path}"],
  "pre_shell": ["./scripts/check-command {command}"]
}
```

- Lệnh `post_edit` chạy sau khi `edit`, `write` hoặc `delete` thay đổi một tệp của dự án; `{path}` là tệp đó. Mô hình đọc được mỗi hook có đạt hay không, và đầu ra của hook bị lỗi.
- Lệnh `pre_shell` chạy trước mỗi lời gọi `shell`; `{command}` là lệnh. Hook bị lỗi sẽ chặn lời gọi, và mô hình đọc đầu ra của nó.

Các giá trị được đặt trong dấu nháy cho shell. Hook chạy như lời gọi `shell`: trong sandbox, với cùng quyền và cùng phê duyệt; phần phê duyệt của chúng hiển thị `hook`. Tệp không hợp lệ bị bỏ qua kèm cảnh báo.

## Tác tử

Tác tử là một tập chỉ dẫn với công cụ và giới hạn riêng. Mặc định, `planner` trả lời trong Plan và `coder` trong Build, và F6 luôn thực hiện kế hoạch bằng `coder`. Chat không dùng tác tử.

| Tác tử | Chế độ | Công cụ | Mục đích |
|---|---|---|---|
| `planner` | Plan | tất cả | Viết kế hoạch triển khai theo từng bước, kèm các tệp mà mỗi bước thay đổi. |
| `coder` | Build | tất cả | Thực hiện thay đổi và kiểm tra bằng các bài kiểm thử của dự án. |
| `explorer` | Plan | `read`, `grep`, `glob`, `list` | Trả lời một việc được làm ở đâu và thế nào trong mã, kèm `đường_dẫn:dòng`. |
| `reviewer` | Build, Chỉ đọc | `read`, `grep`, `glob`, `list`, `shell` | Rà soát các thay đổi Git chưa commit để tìm lỗi, rủi ro bảo mật và vi phạm `AGENTS.md`. |
| `packager` | Build | tất cả | Duy trì việc đóng gói Arch Linux: `PKGBUILD`, `.SRCINFO`, `makepkg` và `namcap`. |
| `committer` | Build, Chỉ đọc | `read`, `grep`, `glob`, `list`, `shell` | Viết thông điệp Conventional Commit cho các thay đổi đã stage, không commit. |

Chỉ `planner` trả lời bằng một kế hoạch cho F6 và F7. `reviewer` và `committer` hỏi xác nhận trước mỗi lệnh Git không có trong `shell_allow`, ví dụ `git diff` và `git status`.

- `/agent TÊN` cho tác tử trả lời các lượt Plan và Build tiếp theo và chọn chế độ của nó. Cuộc trò chuyện giữ tác tử và chân trang hiển thị nó cạnh chế độ. `/agent` không có tên quay về `planner` và `coder`.
- `/agents` liệt kê các tác tử cùng nguồn gốc và mô tả, đánh dấu tác tử hiện tại và hiển thị các tệp dự án không dùng được.
- `#TÊN nhiệm_vụ` gửi một tin nhắn cho một tác tử. Mô hình chỉ nhận nhiệm vụ, và lượt dùng chế độ của tác tử hoặc của cuộc trò chuyện (Plan khi ở Chat). Gõ `#` ở đầu prompt sẽ gợi ý các tác tử. Nếu TÊN không phải tác tử, tin nhắn được gửi nguyên văn.

### Tác tử của dự án

Trong dự án có `AGENTS.md`, tệp `.agents/agents/TÊN.md` thêm một tác tử hoặc thay thế tác tử tích hợp sẵn cùng tên. Ferret chỉ đọc tệp này bên trong dự án, không đi theo liên kết tượng trưng, tối đa 32 KiB.

```markdown
---
name: docs
description: Updates the documentation of a change
tools: [read, grep, glob, list, edit, write]
mode: build
permission: ask
model: qwen2.5-coder:7b
max_steps: 24
temperature: 0.3
---
You update the Markdown pages under docs/.
```

| Trường | Giá trị |
|---|---|
| `name` | Bắt buộc. Tên tệp không có `.md`: chữ cái Latin, chữ số, `-` và `_`, tối đa 64 ký tự. |
| `description` | Bắt buộc. Một dòng; mô hình đọc nó để chọn tác tử nhận nhiệm vụ. |
| `tools` | Tên công cụ, kể cả `delegate`, dạng `[a, b]`, các dòng bắt đầu bằng `- ` hoặc phân cách bằng dấu phẩy. Nếu không có, mọi công cụ của chế độ. |
| `mode` | `plan` hoặc `build`. |
| `permission` | `ask`, `auto`, `full` hoặc `read_only`. |
| `model` | Tên một mô hình Ollama hoặc đường dẫn tuyệt đối tới tệp GGUF. Nếu không có, mô hình của cuộc trò chuyện. |
| `max_steps` | Từ 1 đến 1024. |
| `temperature` | Từ 0 đến 5. |

Phần văn bản sau frontmatter là chỉ dẫn của tác tử và không được để trống. Các trường khác bị bỏ qua. Tác tử không bao giờ có nhiều quyền hơn phiên cho phép: tác tử `plan` không bao giờ thay đổi tệp, lượt Plan vẫn chỉ đọc, và `permission` chỉ có thể làm mức của `/permissions` chặt hơn. Khi tác tử dùng mô hình khác, Ferret hiển thị cảnh báo và tải mô hình đó cho lượt của nó.

### Giao việc

Với `delegate`, một tác tử giao một nhiệm vụ trọn vẹn cho tác tử khác. Tác tử được giao bắt đầu mà không có cuộc trò chuyện: nó chỉ nhận chỉ dẫn của mình và nhiệm vụ. Nó chạy trong giới hạn của lượt gọi và của tệp riêng, và không thể giao việc tiếp. Các bước của nó hiện dưới lời gọi, ba bước cuối trừ khi Ctrl+T mở rộng, và các yêu cầu phê duyệt bắt đầu bằng tên của nó. Bên gọi nhận câu trả lời cuối cùng, tối đa 2 KiB, và các tệp đã thay đổi bằng `edit`, `write` và `delete`; các tệp do lệnh thay đổi không được liệt kê.

## Bàn phím

| Phím | Thao tác |
|---|---|
| Enter | Gửi |
| Shift+Enter, Alt+Enter, Ctrl+J | Xuống dòng |
| ↑ / ↓ | Các prompt bạn đã gửi, từ mọi cuộc trò chuyện; ↓ sau mục mới nhất sẽ khôi phục bản nháp |
| Home / Ctrl+A, End / Ctrl+E | Đầu hoặc cuối dòng |
| Shift+Tab | Chat / Plan / Build |
| Alt+M | Bộ chọn mô hình |
| Alt+S | Cài đặt suy luận |
| ← | Trung tâm luồng: lọc theo trạng thái bằng Tab, nhóm theo dự án bằng g. Mở, tạo hoặc xóa phải chờ câu trả lời đang chạy kết thúc |
| F2 | Cảnh báo: k giữ · Esc bỏ · Ctrl+O sao chép |
| F3 | Tìm văn bản |
| Ctrl+T | Mở rộng đầu ra của lệnh, công cụ và suy luận |
| PgUp / PgDn | Cuộn cuộc trò chuyện |
| Ctrl+O | Sao chép câu trả lời cuối dưới dạng Markdown |
| y / n / a / s | Khi duyệt một công cụ: cho phép, từ chối kèm lý do tùy chọn, luôn cho phép công cụ này, dừng lượt |
| F6 / F7 | Chấp nhận hoặc từ chối kế hoạch hay thao tác với tệp |
| Esc | Ngắt câu trả lời hoặc lệnh |
| Ctrl+C / Ctrl+C Ctrl+C | Xóa ô nhập / thoát |
| Ctrl+D × 2 | Xóa cuộc trò chuyện |
| ? | Phím tắt |

Văn bản tự xuống dòng và ô nhập mở rộng tối đa sáu dòng. Nhập `/` để lọc lệnh và nhấn Tab để hoàn thành. Cuộc trò chuyện hiển thị Markdown đã định dạng và tô màu cú pháp; dấu phân cách khối mã và ký hiệu tiêu đề vẫn hiển thị. Ctrl+O sao chép Markdown gốc, gồm dấu phân cách khối mã và tên ngôn ngữ.

## Lệnh

| Lệnh | Thao tác |
|---|---|
| `/chat`, `/plan`, `/build` | Chọn chế độ. |
| `/agent [TÊN]`, `/agents` | Chọn hoặc liệt kê tác tử, như mô tả trong phần Tác tử. |
| `/new`, `/clear` | Bắt đầu cuộc trò chuyện mới ở Chat. |
| `/sessions`, `/resume` | Mở trung tâm luồng: Tab/Shift+Tab lọc · g nhóm · ↑/↓ · Enter · Esc · n mới · Ctrl+D ×2 xóa. |
| `/rename TIÊU_ĐỀ` | Đổi tên cuộc trò chuyện. |
| `/delete confirm` | Xóa cuộc trò chuyện. |
| `/export TỆP` | Lưu cuộc trò chuyện dạng Markdown vào thư mục làm việc. Tệp không được tồn tại sẵn. |
| `/retry`, `/regen` | Tạo lại câu trả lời cuối. |
| `/edit VĂN_BẢN` | Thay tin nhắn cuối của bạn và tạo lại câu trả lời. |
| `/system VĂN_BẢN` | Đặt tin nhắn hệ thống của cuộc trò chuyện. |
| `/compact` | Tóm tắt các lượt cũ bằng mô hình hiện tại, như mô tả trong Tốc độ và ngữ cảnh. |
| `/undo` | Khôi phục các tệp mà lượt Build cuối đã thay đổi và xóa lượt đó, như mô tả trong Checkpoints. |
| `/bench` | Đo tốc độ của mô hình hiện tại, như mô tả trong Benchmark. |
| `/model`, `/gguf` | Mở bộ chọn mô hình và bảng mức suy luận; `/gguf` chỉ liệt kê tệp GGUF. |
| `/default MÔ_HÌNH` | Lưu mô hình mặc định. |
| `/import ĐƯỜNG_DẪN` | Thêm tệp GGUF vào bộ chọn bằng đường dẫn tuyệt đối. |
| `/forget ĐƯỜNG_DẪN` | Gỡ tệp GGUF đã nhập khỏi bộ chọn. Tệp vẫn được giữ. |
| `/inspect ĐƯỜNG_DẪN` | Hiển thị siêu dữ liệu của tệp GGUF. |
| `/storage THƯ_MỤC` | Đổi thư mục mô hình (đường dẫn tuyệt đối). |
| `/devices` | Hiển thị phiên bản runtime, thiết bị llama.cpp và bộ nhớ. |
| `/set`, `/settings` | Cài đặt suy luận, mô tả bên dưới. |
| `/permissions` | Chọn mức quyền của Build. |
| `/cd [THƯ_MỤC]` | Hiển thị hoặc đổi thư mục làm việc. |
| `/workspace THƯ_MỤC` | Mở thư mục dự án trong cuộc trò chuyện mới. |
| `/read ĐƯỜNG_DẪN` | Hiển thị tệp dự án, tối đa 32 KiB. |

Các kiểu nhập khác:

- `!lệnh` chạy lệnh shell trong thư mục làm việc, ví dụ `!pwd`. Đầu ra (tối đa 32 KiB) được thu gọn dưới lệnh, lưu vào cuộc trò chuyện và gửi kèm tin nhắn tiếp theo. Esc để ngắt. Không dùng được trong Plan.
- `@path/to/file` đính kèm tệp dự án vào tin nhắn.
- `#explorer nhiệm_vụ` gửi tin nhắn cho một tác tử.
- `$example` dùng skill `.agents/skills/example/SKILL.md`. Gợi ý lấy từ `AGENTS.md` và thư mục skill của dự án.

Mỗi lần mở sẽ bắt đầu một cuộc trò chuyện mới. Khi tiếp tục cuộc trò chuyện của thư mục khác, Enter chuyển sang thư mục đó và Esc hủy.

### Checkpoints

Trước mỗi lượt Build, Ferret ghi lại các tệp của dự án, và sau lượt đó lại ghi lại lần nữa. `/undo` khôi phục các tệp mà lượt gần nhất còn điểm kiểm tra đã thay đổi, rồi xóa lượt đó cùng các tin nhắn sau nó khỏi cuộc trò chuyện. Lặp lại `/undo` sẽ lùi thêm một lượt. Tệp đã thay đổi sau lượt, ví dụ trong trình soạn thảo của bạn, được giữ lại và liệt kê. Ferret giữ 20 điểm kiểm tra gần nhất của mỗi cuộc trò chuyện.

Trong kho Git, điểm kiểm tra là các commit dưới `refs/ferret/` được tạo bằng một chỉ mục riêng: chỉ mục, nhánh và stash của bạn không thay đổi. Trong các thư mục khác, Ferret sao chép tối đa 2000 tệp và 64 MiB vào `$XDG_STATE_HOME/argvus/ferret/checkpoints/`, bỏ qua `.git`, `target` và `node_modules`. Tệp bị lệnh thay đổi ngoài dự án sẽ không được khôi phục.

### Benchmark

`/bench` gửi cùng một prompt tới mô hình hiện tại, sinh 128 token với nhiệt độ 0 và seed 1, rồi hiển thị tốc độ xử lý prompt và tốc độ sinh. Mỗi lần chạy được lưu cùng cài đặt khởi chạy của mô hình, và kết quả hiển thị năm lần chạy gần nhất của cùng mô hình kèm mức thay đổi tốc độ, để bạn so sánh các giá trị `/set`.

## Chế độ headless

`-p NHIỆM_VỤ` chạy một lượt không có giao diện, dành cho script và Makefile:

```bash
argvus ferret -p "Xem xét các thay đổi chưa commit" --agent reviewer --permission read-only
git diff | argvus ferret -p - --mode plan
```

| Tùy chọn | Giá trị |
|---|---|
| `-p`, `--prompt` | Nhiệm vụ. `-` đọc nhiệm vụ từ đầu vào chuẩn. |
| `--agent` | Tên một tác tử. |
| `--mode` | `chat`, `plan` hoặc `build`. Mặc định: `build`. |
| `--permission` | `ask`, `auto`, `full` hoặc `read-only`. Mặc định: `ask`. |
| `--model` | Một mô hình Ollama hoặc đường dẫn GGUF tuyệt đối. Mặc định: mô hình mặc định đã lưu. |
| `--workspace` | Thư mục dự án. Mặc định: thư mục hiện tại. |

Câu trả lời được ghi ra đầu ra chuẩn; lời gọi công cụ, các bước của tác tử được giao việc và cảnh báo được ghi ra luồng lỗi chuẩn. Không ai có thể phê duyệt lời gọi, nên các lời gọi cần xác nhận sẽ bị từ chối và mô hình được báo lý do; hãy chọn bằng `--permission` những gì nhiệm vụ cần. Cuộc trò chuyện không được lưu. Mã thoát là 0 khi lượt kết thúc bằng một câu trả lời, 1 khi lượt dừng hoặc lỗi, và 2 khi tùy chọn không hợp lệ hoặc thiếu mô hình.

## Cài đặt suy luận

Giá trị bạn không đặt sẽ dùng mặc định của mô hình và runtime, giống `llama-cli` và `ollama run`, và không được gửi đi. Ferret chỉ đặt ngữ cảnh: 4096 token ở Chat và 8192 ở Plan và Build, trừ khi bạn chọn giá trị khác.

### Lệnh /set

```text
/set --temp=0.7 -c=4096            đặt giá trị bằng cờ của llama.cpp
/set temperature=0.7 context=4096  hoặc bằng tên cài đặt
/set reset --temp                  xóa một giá trị
/set reset all                     xóa mọi giá trị chung
/set                               mở màn hình cài đặt
```

Mỗi giá trị cần dấu `=`, và một dòng có thể đặt nhiều giá trị. `/set` đổi các giá trị chung rồi hiển thị lệnh tương đương. Với mô hình Ollama, `-c`, `-t`, `-ngl` và `-b` lần lượt đặt `num_ctx`, `num_thread`, `num_gpu` và `num_batch`. `extra_args` nhận phần còn lại của dòng, ví dụ `/set extra_args=--no-warmup --mlock`.

Dạng theo vị trí `/set Vulkan0 3 4 2048 0.7 512 0.95 40 1.1 -` vẫn hoạt động nhưng đã lỗi thời.

### Màn hình cài đặt

`Alt+S`, `/settings` hoặc `/set` không có đối số sẽ mở màn hình cài đặt. Mỗi dòng hiển thị giá trị, cờ và nguồn: mặc định của mô hình, mặc định của Ferret, chung hoặc mô hình này. Các dòng mà runtime hiện tại không dùng sẽ bị làm mờ. Cuối màn hình hiển thị lệnh tương đương.

| Phím | Thao tác |
|---|---|
| ↑ / ↓, PgUp / PgDn, Home / End | Di chuyển |
| Enter | Sửa giá trị; Enter áp dụng, Esc hủy, giá trị trống sẽ xóa |
| ← / → | Chọn trong các giá trị cho phép hoặc thiết bị đã phát hiện |
| Del, Backspace | Xóa giá trị |
| Tab | Chuyển giữa giá trị chung và giá trị của mô hình hiện tại |
| Ctrl+S | Lưu |
| Ctrl+O | Sao chép lệnh `llama-server` tương đương hoặc tùy chọn Ollama |
| Esc | Đóng; nếu còn thay đổi chưa lưu, Enter sẽ bỏ chúng và phím khác tiếp tục chỉnh sửa |

Giá trị của mô hình chỉ thay thế giá trị chung cho chính mô hình đó. Mô hình GGUF được nhận diện theo đường dẫn, mô hình Ollama theo tên.

### Cài đặt khởi chạy (llama.cpp)

Đây là các tùy chọn của `llama-server`. Thay đổi sẽ khởi động lại `llama-server` ở tin nhắn tiếp theo.

| Cài đặt | Cờ | Giá trị | Ý nghĩa |
|---|---|---|---|
| `device` | `--device`, `-dev` | `none` hoặc các tên cách nhau bằng dấu phẩy, như `Vulkan0` | Thiết bị dùng để suy luận. `none` chỉ dùng CPU. |
| `gpu_layers` | `-ngl`, `--gpu-layers`, `--n-gpu-layers` | số, `auto`, `all` | Các lớp mô hình đặt lên GPU. |
| `threads` | `-t`, `--threads` | từ 1 trở lên | Luồng CPU dùng để sinh văn bản. |
| `threads_batch` | `-tb`, `--threads-batch` | từ 1 trở lên | Luồng CPU dùng để đọc prompt. |
| `context` | `-c`, `--ctx-size` | 256 đến 4194304 | Kích thước ngữ cảnh tính bằng token. Mặc định: 4096 ở Chat, 8192 ở Plan và Build. |
| `batch` | `-b`, `--batch-size` | từ 1 trở lên | Kích thước lô logic khi đọc prompt. |
| `ubatch` | `-ub`, `--ubatch-size` | từ 1 trở lên | Kích thước lô vật lý. |
| `flash_attn` | `-fa`, `--flash-attn` | `on`, `off`, `auto` | Flash attention. |
| `cache_type_k` | `-ctk`, `--cache-type-k` | `f32`, `f16`, `bf16`, `f8_e4m3`, `q8_0`, `q4_0`, `q4_1`, `iq4_nl`, `q5_0`, `q5_1` | Kiểu dữ liệu của bộ nhớ đệm K. Kiểu lượng tử hóa dùng ít bộ nhớ hơn. |
| `cache_type_v` | `-ctv`, `--cache-type-v` | giống `cache_type_k` | Kiểu dữ liệu của bộ nhớ đệm V. |
| `load_mode` | `-lm`, `--load-mode` | `auto`, `none`, `mmap`, `mlock`, `mmap+mlock`, `dio` | Cách nạp tệp mô hình vào bộ nhớ. |
| `extra_args` | — | đối số của `llama-server` | Các tùy chọn khác của `llama-server`. |

### Cài đặt lấy mẫu (llama.cpp và Ollama)

Các giá trị này đi kèm mỗi yêu cầu và có hiệu lực từ tin nhắn tiếp theo, không cần khởi động lại.

| Cài đặt | Cờ | Giá trị | Ý nghĩa |
|---|---|---|---|
| `temperature` | `--temp`, `--temperature` | 0 đến 5 | Độ ngẫu nhiên của câu trả lời. Giá trị thấp dễ đoán hơn. |
| `top_k` | `--top-k` | 0 đến 100000 | Chỉ chọn trong k token có xác suất cao nhất. 0 để tắt. |
| `top_p` | `--top-p` | 0 đến 1 | Chọn trong các token có xác suất cao nhất cho tới tổng xác suất này. |
| `min_p` | `--min-p` | 0 đến 1 | Loại các token có xác suất thấp hơn tỉ lệ này so với token có xác suất cao nhất. |
| `typical_p` | `--typical`, `--typical-p` | 0 đến 1 | Lấy mẫu điển hình cục bộ. 1 để tắt. |
| `repeat_penalty` | `--repeat-penalty` | 0 đến 5 | Phạt token bị lặp. 1 để tắt. |
| `repeat_last_n` | `--repeat-last-n` | từ -1 trở lên | Số token gần nhất được kiểm tra lặp. -1 dùng toàn bộ ngữ cảnh. |
| `presence_penalty` | `--presence-penalty` | -2 đến 2 | Phạt token đã xuất hiện. |
| `frequency_penalty` | `--frequency-penalty` | -2 đến 2 | Mức phạt tăng theo số lần token xuất hiện. |
| `seed` | `-s`, `--seed` | 0 đến 4294967295 | Hạt giống ngẫu nhiên. Cùng hạt giống và cùng giá trị sẽ lặp lại câu trả lời. |
| `max_tokens` | `-n`, `--n-predict`, `--predict` | từ 1 trở lên, nhỏ hơn ngữ cảnh | Độ dài tối đa của câu trả lời. Gửi tới Ollama dưới tên `num_predict`. |

### Cài đặt Ollama

| Cài đặt | Cờ | Giá trị | Ý nghĩa |
|---|---|---|---|
| `num_ctx` | `-c` với mô hình Ollama | 256 đến 4194304 | Kích thước ngữ cảnh. Mặc định: 4096 ở Chat, 8192 ở Plan và Build. |
| `num_gpu` | `-ngl` với mô hình Ollama | từ -1 trở lên | Số lớp đặt lên GPU. |
| `num_thread` | `-t` với mô hình Ollama | từ 1 trở lên | Luồng CPU. |
| `num_batch` | `-b` với mô hình Ollama | từ 1 trở lên | Kích thước lô khi đọc prompt. |
| `keep_alive` | — | khoảng thời gian như `5m`, `1h`, `0` hoặc `-1` | Thời gian Ollama giữ mô hình trong bộ nhớ. `-1` giữ mãi. |

### Cài đặt tác tử (Plan và Build)

| Cài đặt | Cờ | Giá trị | Ý nghĩa |
|---|---|---|---|
| `max_steps` | — | 1 đến 1024 | Số bước mô hình mà một lượt Plan hoặc Build được thực hiện. Mặc định: 16. |

Một lượt cũng dừng khi mô hình yêu cầu cùng một lệnh gọi công cụ, với cùng đối số, lần thứ ba.

### Cài đặt shell (Build)

Các giá trị này là chung: mô hình không thể ghi đè chúng.

| Cài đặt | Cờ | Giá trị | Ý nghĩa |
|---|---|---|---|
| `shell_allow` | — | các lệnh cách nhau bằng dấu phẩy, như `cargo check, cargo test, git status, git diff` | Các lệnh chạy trong sandbox không cần xác nhận: ở Tự động ngay cả khi có mạng, ở Chỉ đọc dù lệnh thường phải hỏi. Một lệnh khớp khi các từ đầu tiên của nó là một mục và nó không chứa `;`, `&`, `\|`, `>`, `<`, dấu backtick hay `$(`. Mặc định để trống. |
| `ro_binds` | — | các thư mục cách nhau bằng dấu phẩy, như `~/.cargo/bin, ~/.rustup` | Các thư mục được gắn chỉ đọc vào sandbox ở cùng đường dẫn. `~/` là thư mục home của bạn. Các thư mục `bin` trong số đó đứng đầu `PATH`. |

Trong `/set`, một danh sách nhận các từ tiếp theo cho đến cài đặt kế tiếp, ví dụ `/set shell_allow=cargo check, cargo test`.

### Đối số do Ferret quản lý

Ferret luôn khởi chạy `llama-server` với mô hình, `--host 127.0.0.1`, một cổng trống, khóa API ngẫu nhiên, `--offline`, `--no-webui`, `--jinja`, `--parallel 1` và `--no-context-shift`. `extra_args` từ chối các tùy chọn mở máy chủ ra mạng, bật giao diện web, công cụ hay tác tử của nó, hoặc nạp mô hình khác, chẳng hạn `--host`, `--port`, `--api-key`, `-m` và `-hf`. Tùy chọn đã có cài đặt riêng, như `-c`, sẽ bị từ chối kèm tên cài đặt đó.

### Suy luận

| Cài đặt | Cờ | Giá trị | Ý nghĩa |
|---|---|---|---|
| `effort` | — | `off`, `on`, `low`, `medium`, `high` | Mức suy luận cho Ollama và llama.cpp. Đặt trong nhóm Suy luận của cài đặt hoặc bằng `/set effort=high`; `reasoning` và `think` được chấp nhận như bí danh. |

Một số mô hình, như `qwen3`, suy luận trước khi trả lời và phát luồng phần suy luận đó trước. Ferret hiển thị trực tiếp trong một khối mờ "Đang suy nghĩ…" với sáu dòng cuối. Khi câu trả lời bắt đầu, khối thu gọn thành một dòng, "Suy luận · N dòng · Ctrl+T", và Ctrl+T mở rộng nó. Ferret không lưu phần suy luận và không gửi lại cho mô hình. Plan và Build hiển thị ở từng bước; phần suy luận của tác tử được giao việc vẫn ẩn. Để có câu trả lời nhanh hơn với mô hình Ollama, tắt suy luận bằng `/set effort=off` hoặc trong cài đặt (Alt+S). Ở chế độ headless, khi mô hình bắt đầu suy luận, Ferret ghi thông báo "Đang suy nghĩ…" ra luồng lỗi chuẩn; bản thân phần suy luận không được in.

Chọn mô hình hỗ trợ mức suy luận sẽ mở bảng «Chọn mức suy luận cho <model>». Enter lưu mức đó làm mặc định của mô hình cho mọi cuộc trò chuyện và xóa lựa chọn chỉ dành cho cuộc trò chuyện hiện tại. `s` chỉ dùng mức đó trong cuộc trò chuyện hiện tại; mức được lưu cùng cuộc trò chuyện và giữ nguyên khi tiếp tục. Esc quay lại danh sách mô hình. «(mặc định)» đánh dấu mặc định riêng của mô hình, «(hiện tại)» đánh dấu mức đang dùng. Mô hình không có điều khiển suy luận được chọn trực tiếp. Các mức phụ thuộc vào mô hình: gpt-oss nhận thấp, trung bình (mặc định) và cao; mô hình suy luận như qwen3 nhận tắt và bật (mặc định bật); mô hình khác không nhận cài đặt nào. Mức không được chấp nhận sẽ được điều chỉnh: bật thành mặc định của mô hình, tắt trên gpt-oss thành thấp (gpt-oss không thể tắt suy luận), và mọi mức trên mô hình tắt/bật thành bật. Mức có hiệu lực: lựa chọn của cuộc trò chuyện, rồi cài đặt mô hình, rồi cài đặt chung.

### Tốc độ và ngữ cảnh

Sau mỗi câu trả lời, dòng trạng thái hiển thị `[ Prompt: … t/s | Generation: … t/s ]` giống `llama-cli`, cùng ngữ cảnh đang dùng. Khi cuộc trò chuyện không còn vừa ngữ cảnh, Ferret bỏ các lượt cũ nhất khỏi yêu cầu và hiển thị cảnh báo. Các lượt đó vẫn nằm trong cuộc trò chuyện đã lưu. Ferret dành `max_tokens`, hoặc một phần tư ngữ cảnh, cho câu trả lời.

Trong Plan và Build, Ferret trước tiên thay các kết quả công cụ cũ nhất bằng một ghi chú ngắn cho mô hình biết cách đọc lại chúng, và giữ nguyên kết quả mới nhất; chỉ sau đó nó mới bỏ các lượt. Nếu bạn không đặt ngữ cảnh, Plan và Build dùng 8192 token. Giá trị dưới 8192 do bạn đặt sẽ hiển thị cảnh báo ở Plan và Build: Alt+S mở phần cài đặt để tăng ngữ cảnh.

`/compact` yêu cầu mô hình hiện tại tóm tắt mọi lượt trừ hai lượt cuối. Các yêu cầu sau gửi bản tóm tắt thay cho những lượt đó, và một lần `/compact` mới sẽ mở rộng bản tóm tắt. Cuộc trò chuyện đã lưu vẫn giữ mọi tin nhắn; sửa hoặc sinh lại một tin nhắn đã được tóm tắt sẽ xóa bản tóm tắt.

## Quyền

`/permissions` chọn những gì Build được làm:

- **Hỏi**: xác nhận truy cập mạng và truy cập ngoài dự án. Lệnh chạy trong sandbox Bubblewrap không có mạng.
- **Tự động**: như Hỏi, và còn chạy các lệnh trong `shell_allow` có mạng mà không cần xác nhận.
- **Toàn quyền**: chạy công cụ Build không cần xác nhận, trực tiếp bằng tài khoản của bạn, trừ các tệp ngoài thư mục làm việc.
- **Chỉ đọc**: xác nhận thay đổi tệp và các lệnh. Lệnh chỉ thấy dự án ở chế độ chỉ đọc; các lệnh trong `shell_allow` chạy không cần xác nhận.

Xóa tệp, ghi đè tệp đã thay đổi và mọi tệp ngoài thư mục làm việc luôn cần xác nhận. Khi duyệt, y hoặc F6 cho phép; n từ chối và cho bạn nhập lý do để mô hình đọc (Enter gửi lý do, F7 từ chối không kèm lý do); a cho phép cùng công cụ với cùng lý do cho đến khi bạn bắt đầu hoặc mở cuộc trò chuyện khác hay đổi thư mục làm việc; s dừng lượt. Trong sandbox, thư mục home trống ngoại trừ các thư mục `ro_binds`, Cargo dùng một `CARGO_HOME` tạm thời, còn `/etc/ssl` và `/etc/ld.so.cache` vẫn sẵn có. Khi duyệt một chỉnh sửa hoặc việc thay thế tệp, thay đổi được hiển thị dưới dạng diff, tối đa 40 dòng. Trong cuộc trò chuyện, khi sửa tệp chỉ thao tác và đường dẫn tệp được hiển thị; Ctrl+T hiển thị kết quả của công cụ. Đổi thư mục làm việc sẽ đưa quyền về Hỏi.

## Tệp và cấu hình

- Cuộc trò chuyện, lịch sử prompt (1000 mục mới nhất) và kết quả `/bench` (SQLite): `$XDG_DATA_HOME/argvus/ferret/history.sqlite3` (`~/.local/share/argvus/ferret/history.sqlite3`).
- Điểm kiểm tra ngoài Git: `$XDG_STATE_HOME/argvus/ferret/checkpoints/` (`~/.local/state/argvus/ferret/checkpoints/`).
- Hook của dự án: `.agents/hooks.json` trong dự án có `AGENTS.md`.
- Mô hình được quản lý: `$XDG_DATA_HOME/argvus/ferret/models/`.
- Cấu hình ARGVUS: `~/.config/argvus/config/extensions.json`, trong mục `ferret`:
  - `default_model`: mô hình được chọn khi mở;
  - `model_directory`: thư mục mô hình;
  - `inference`: cài đặt suy luận chung;
  - `models`: giá trị cho từng mô hình;
  - `shell`: `allow` và `ro_binds`, các cài đặt shell;
  - `mcp`: các máy chủ MCP, mỗi máy chủ có `command`, `args`, `env` và `enabled`.

Cài đặt do phiên bản cũ lưu sẽ được chuyển đổi ở lần khởi chạy kế tiếp. Các giá trị trùng với mặc định cũ sẽ bị xóa để mặc định của mô hình được áp dụng. Dữ liệu trong `$XDG_DATA_HOME/argvus/prompt` được chuyển sang `$XDG_DATA_HOME/argvus/ferret`.

## Khắc phục sự cố

- **Ferret báo cần `argvus-ai`**: cài bằng `sudo pacman -S argvus-ai`.
- **Không có GPU trong `llama-server --list-devices`**: cài `ggml-vulkan` và driver Vulkan cho GPU của bạn, rồi kiểm tra `vulkaninfo --summary`.
- **`llama-server` không khởi động hoặc thiếu bộ nhớ**: giảm `-ngl` hoặc ngữ cảnh (`-c`), hoặc dùng `-ctk=q8_0 -ctv=q8_0`. `--device=none` chạy trên CPU.
- **Mô hình Ollama không có trong bộ chọn**: tải bằng `ollama pull` và kiểm tra bằng `ollama --version` rằng Ollama là bản 0.40 trở lên.
- **Ferret báo tin nhắn cuối vượt quá ngữ cảnh**: tăng ngữ cảnh bằng `-c` hoặc rút ngắn tin nhắn.
