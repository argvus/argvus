# ARGVUS Ferret

`argvus-ai`에서 ARGVUS Ferret을 사용할 수 있으면 AI 에이전트 메뉴에 먼저 표시됩니다.

ARGVUS Ferret는 로컬 언어 모델과 대화하는 터미널 애플리케이션입니다. GGUF 모델은 llama.cpp로, Ollama에 설치한 모델은 Ollama로 실행합니다. 추론은 컴퓨터 안에서만 이루어집니다. Ferret은 루프백 인터페이스로만 런타임과 통신하며 Ollama 클라우드 모델은 사용하지 않습니다.

```bash
argvus ferret
argvus ferret --workspace /path/to/project
argvus ferret --help
argvus ferret -p "커밋하지 않은 변경 사항을 검토해 줘" --agent reviewer --permission read-only
```

`--workspace`를 지정하면 Plan과 Build가 읽고 변경할 수 있는 프로젝트 디렉터리를 연 상태로 시작합니다. 런처처럼 터미널 밖에서 실행하면 터미널 창에서 열립니다.

## 패키지

| 패키지 | 필수 | 제공 내용 |
|---|---|---|
| `argvus` | 예 | `argvus ferret` 명령. `llama-cpp`, `ollama` 0.40 이상, `bubblewrap`에 의존합니다. |
| `argvus-ai` | 예 | Ferret을 활성화하고 런처와 AI 메뉴에 추가합니다. 없으면 `argvus ferret`이 설치 방법을 보여 주고 종료합니다. |
| `llama-cpp` | 예 | GGUF 모델을 실행하는 `llama-server`와 `llama-cli`. |
| `ggml` | 예 | llama.cpp의 텐서 라이브러리와 CPU 백엔드. `llama-cpp`와 함께 설치됩니다. |
| `ollama` | 예 | Ollama 런타임과 `ollama` 명령. |
| `bubblewrap` | 예 | Build가 실행하는 명령의 샌드박스. |

```bash
sudo pacman -S --needed argvus-ai llama-cpp ollama
```

GPU 백엔드가 없으면 두 런타임 모두 CPU에서 동작합니다. `argvus-ai`를 제거해도 대화와 모델은 남아 있습니다.

## GPU 가속

### Vulkan을 사용하는 llama.cpp

Vulkan은 AMD, Intel, NVIDIA GPU에서 동작합니다. llama.cpp의 Vulkan 백엔드, Vulkan 로더, GPU 드라이버를 설치하세요.

| 패키지 | 용도 |
|---|---|
| `ggml-vulkan` | llama.cpp의 Vulkan 백엔드. `ggml`과 `vulkan-icd-loader`에 의존합니다. |
| `vulkan-icd-loader` | Vulkan 로더. 설치된 Vulkan 드라이버를 찾습니다. |
| `vulkan-radeon` | AMD GPU용 Vulkan 드라이버. |
| `vulkan-intel` | Intel GPU용 Vulkan 드라이버. |
| `nvidia-utils` | 독점 드라이버를 사용하는 NVIDIA GPU용 Vulkan 드라이버. |
| `vulkan-nouveau` | 오픈 소스 Nouveau 드라이버를 사용하는 NVIDIA GPU용 Vulkan 드라이버. |
| `vulkan-tools` | 선택 사항. 드라이버를 확인하는 `vulkaninfo`를 제공합니다. |

```bash
sudo pacman -S --needed ggml-vulkan vulkan-icd-loader vulkan-radeon   # AMD
sudo pacman -S --needed ggml-vulkan vulkan-icd-loader vulkan-intel    # Intel
sudo pacman -S --needed ggml-vulkan vulkan-icd-loader nvidia-utils    # NVIDIA
```

GPU가 인식되는지 확인합니다:

```bash
vulkaninfo --summary
llama-server --list-devices
```

```text
Available devices:
  Vulkan0: NVIDIA GeForce GTX 750 Ti (2294 MiB, 1030 MiB free)
```

Ferret에서는 `/devices`로 같은 목록과 llama.cpp, Ollama 버전, 시스템 메모리를 확인할 수 있습니다. 장치와 그 장치에 올릴 모델 레이어 수를 지정합니다:

```text
/set --device=Vulkan0 -ngl=all
```

모델이 비디오 메모리에 들어가지 않으면 `-ngl=20`처럼 레이어 수를 줄이세요. 나머지 레이어는 CPU에서 실행됩니다. `--device=none`은 CPU만 사용합니다. 장치를 지정하지 않으면 llama.cpp가 선택하며, 이때 `llama-server`가 시작되지 않으면 Ferret이 `--device=none`이나 특정 장치를 제안합니다.

`ggml`에는 다음과 같은 선택 백엔드도 있습니다: `ggml-cuda`(NVIDIA CUDA), `ggml-hip`(AMD ROCm), `ggml-blas`(CPU의 BLAS), `ggml-openvino`(OpenVINO).

### Ollama

`ollama-vulkan`은 Ollama에 Vulkan 가속을 추가합니다. `ollama`와 `vulkan-icd-loader`에 의존하며 위와 같은 드라이버를 사용합니다. Arch Linux에는 NVIDIA CUDA용 `ollama-cuda`와 AMD ROCm용 `ollama-rocm`도 있습니다.

```bash
sudo pacman -S --needed ollama-vulkan
```

Ferret은 `127.0.0.1:11434`의 Ollama 서비스를 사용합니다. 실행 중이 아니면 클라우드 모델을 끄고 한 번에 모델 하나만 불러오도록 `ollama serve`를 시작하며, Ferret이 종료될 때 함께 멈춥니다. Ollama를 계속 실행하려면 `sudo systemctl enable --now ollama`로 서비스를 활성화하세요. GPU에 올릴 레이어 수는 Ollama가 정하며, `/set -ngl=N`으로 Ollama 모델의 `num_gpu`를 지정할 수 있습니다.

### 예: GTX 750 Ti

GTX 750 Ti(2 GiB)와 Qwen2.5 3B Q4_K_M에서는 `Vulkan0`, GPU 레이어 3개, 스레드 4개, 컨텍스트 2048, 온도 0.7을 사용합니다:

```text
/set --device=Vulkan0 -ngl=3 -t=4 -c=2048 --temp=0.7
```

llama.cpp에서 같은 값은 `llama-cli -m model.gguf --device Vulkan0 -ngl 3 -t 4 -c 2048 --temp 0.7`입니다. 값이 같으면 Ferret이 표시하는 속도는 `llama-cli`와 일치합니다.

## 모델 받기

llama.cpp로 Hugging Face에서 GGUF 모델을 내려받습니다. `-hf` 옵션은 처음 실행할 때 저장소와 양자화를 llama.cpp 캐시에 내려받습니다:

```bash
llama-cli -hf bartowski/Qwen2.5-1.5B-Instruct-GGUF:Q4_K_M
```

Ollama 모델을 내려받습니다:

```bash
ollama pull qwen2.5-coder:1.5b
```

`/model` 또는 `Alt+M`으로 모델 선택기를 엽니다. 다음이 표시됩니다:

- 모델 디렉터리의 GGUF 파일(기본값 `$XDG_DATA_HOME/argvus/ferret/models/`, `/storage`로 변경)
- `~/.cache/huggingface/hub`, `~/.cache/llama.cpp`, `$HF_HUB_CACHE` 또는 `$HF_HOME/hub`의 GGUF 파일
- `/import`로 추가한 GGUF 파일
- 실행 중인 Ollama의 모델

분할된 GGUF 모델은 모든 부분이 있을 때만 첫 번째 부분으로 한 번 표시됩니다. 현재 모델에는 점이 표시됩니다. 두 번째 열에는 GGUF 설명이나 Ollama 정보가 나옵니다. 입력하면 목록이 필터링되고, Enter로 선택하며 Esc로 닫습니다. GGUF 절대 경로나 Ollama 모델 이름을 직접 입력할 수도 있습니다. Ferret은 로컬 Ollama 모델만 사용하므로 `:cloud` 또는 `-cloud`로 끝나는 이름은 거부됩니다.

## 모드

| 모드 | 동작 |
|---|---|
| Chat | 기본 모드. `llama-cli`, `ollama run`처럼 메시지와 직접 설정한 값만 보냅니다. 도구나 Ferret의 지시는 포함하지 않습니다. |
| Plan | 프로젝트 파일을 나열·검색·읽고 Markdown 계획으로 답합니다. `!` 명령은 막혀 있습니다. |
| Build | 권한 수준에 따라 파일을 만들고 변경하며 명령을 실행합니다. |

바닥글에 현재 모드가 표시됩니다. Shift+Tab으로 모드를 차례로 바꾸고 `/chat`, `/plan`, `/build`로 직접 선택합니다. 대화마다 모드가 저장되며 이전 대화는 Chat으로 열립니다. 계획이 나오면 F6으로 Build에서 실행하고 F7로 계속 계획합니다. Plan과 Build에서는 에이전트가 답합니다. 에이전트 항목을 참고하세요.

세션에서 모델을 처음 사용하는 Plan 또는 Build 턴에서 Ferret은 모델 크기를 확인합니다. GGUF 메타데이터의 매개변수 수(`general.parameter_count` 또는 `general.size_label`), Ollama가 보고하는 매개변수 크기, 또는 `3B`처럼 모델 이름에 적힌 크기를 사용합니다. 매개변수가 70억 개 미만인 모델은 세션마다 모델당 한 번, Plan과 Build의 파일 도구에서 실패할 수 있으며 Chat 모드(Shift+Tab 또는 `/chat`)가 가장 적합하다는 경고를 표시합니다. Plan과 Build는 계속 사용할 수 있습니다. 헤드리스 모드에서는 다른 경고와 마찬가지로 경고가 표준 오류로 출력됩니다.

### 도구

모델은 다음 도구로 프로젝트를 다룹니다. Plan에서는 처음 네 가지와 `delegate`를 씁니다.

| 도구 | 하는 일 |
|---|---|
| `read` | 텍스트 파일을 번호 붙은 줄로 한 번에 400줄씩 읽습니다. 다음 줄은 모델이 `offset`과 `limit`으로 요청합니다. |
| `grep` | 프로젝트, 디렉터리 또는 파일에서 정규식을 찾아 `경로:줄: 텍스트` 형식으로 최대 200개를 돌려줍니다. |
| `glob` | `src/**/*.rs` 같은 경로 패턴으로 파일을 찾습니다. |
| `list` | 디렉터리를 최대 3단계 트리로 보여 줍니다. |
| `edit` | 파일에서 정확한 텍스트를 바꿉니다. 모델이 파일을 미리 읽을 필요는 없습니다. 모델이 모든 항목을 바꾸라고 하지 않는 한 텍스트는 한 번만 나와야 합니다. 모델이 읽은 뒤 바뀐 파일은 거부됩니다. 모델이 빈 `old_string`을 전달하면 빈 파일이 채워집니다. |
| `write` | 없는 디렉터리까지 만들어 파일을 생성하거나, 모델이 읽거나 쓴 파일 전체를 바꿉니다. 이미 있는 빈 파일에는 바로 씁니다. 모델이 읽지 않은 기존 파일은 거부됩니다. 2 KiB 이하이면 내용을 모델에 돌려주고, 같은 호출을 반복하면 파일을 바꿉니다. 더 긴 파일은 먼저 읽어야 합니다. |
| `delete` | 파일을 삭제합니다. |
| `shell` | 권한에서 설명한 대로 명령을 실행합니다. |
| `delegate` | 에이전트에서 설명한 대로 다른 에이전트에게 작업을 맡깁니다. |

같은 대화의 이전 턴에서 Ferret이 `write` 또는 `edit`로 만들거나 바꾼 파일은, 디스크의 내용이 바뀌지 않는 한 읽은 것으로 간주됩니다. 따라서 모델은 다시 읽지 않고도 이 파일을 바꿀 수 있습니다. 모델이 읽지 않은 파일에 `edit`를 실행해도 파일 전체가 읽은 것으로 간주되지는 않습니다.

`grep`과 `glob`은 `.gitignore`와 `.ignore`로 제외된 파일과 바이너리 파일을 건너뜁니다. 어떤 도구도 심볼릭 링크를 따라가거나 `.git`에 들어가지 않으며, `list`, `grep`, `glob`은 `target`과 `node_modules`도 건너뜁니다. 모델은 결과마다 최대 16 KiB를 받습니다.

### ARGVUS와 MCP 도구

`/usr/bin/argvus`가 설치되어 있으면 모델은 다음 도구도 사용합니다.

| 도구 | 하는 일 | Plan |
|---|---|---|
| `argvus__theme_list` | 설치된 데스크톱 테마를 나열합니다(`argvus theme list`). | 예 |
| `argvus__theme_check` | 프로젝트의 테마 디렉터리를 검사합니다(`argvus theme check`). | 예 |
| `argvus__diagnostics` | 패키지 파일, 실패한 서비스, 세션, Hyprland 설정 오류를 검사합니다(`argvus update verify`). | 예 |
| `argvus__theme_apply` | 설치된 테마를 적용합니다(`argvus theme apply`). | 아니요 |

MCP 서버의 도구 이름은 `mcp__서버__도구`입니다. 서버는 ARGVUS 설정에서만 구성하며, `~/.config/argvus/config/extensions.json`의 `ferret.mcp` 아래에 둡니다. 프로젝트는 서버를 추가할 수 없습니다.

```json
{
  "ferret": {
    "mcp": {
      "files": { "command": "mcp-server-filesystem", "args": ["/home/me/notes"], "env": {}, "enabled": true }
    }
  }
}
```

Ferret은 활성화된 서버를 첫 Plan 또는 Build 차례에 시작하고 표준 입출력으로 통신합니다. 서버 이름에는 영문자, 숫자, `-`를 쓸 수 있습니다. 설정이 바뀌면 서버가 다시 시작되며, 시작하지 못한 서버는 경고에 표시되고 제외됩니다. 서버가 읽기 전용으로 표시한 도구는 Plan에서도 확인 없이 실행됩니다. 나머지 MCP 도구와 `argvus__theme_apply`는 샌드박스 밖에서 동작하므로 Build에서만 사용할 수 있고, 권한이 전체 접근이 아니면 확인을 요청합니다.

프로젝트 에이전트의 `tools` 필드에서 `mcp__files__`나 `argvus__`처럼 `__`로 끝나는 이름은 그 이름으로 시작하는 모든 도구를 허용합니다.

### 프로젝트 훅

`AGENTS.md`가 있는 프로젝트에서 `.agents/hooks.json`은 도구 호출 전후에 실행할 명령을 나열합니다.

```json
{
  "post_edit": ["cargo fmt -- {path}"],
  "pre_shell": ["./scripts/check-command {command}"]
}
```

- `post_edit` 명령은 `edit`, `write`, `delete`가 프로젝트 파일을 바꾼 뒤 실행됩니다. `{path}`는 그 파일입니다. 모델은 각 훅의 통과 여부와 실패한 훅의 출력을 받습니다.
- `pre_shell` 명령은 각 `shell` 호출 전에 실행됩니다. `{command}`는 그 명령입니다. 실패한 훅은 호출을 막고, 모델은 그 출력을 받습니다.

값은 셸에 맞게 따옴표로 묶입니다. 훅은 `shell` 호출처럼 샌드박스에서 같은 권한과 승인으로 실행되며, 승인에는 `hook`이 표시됩니다. 잘못된 파일은 경고와 함께 무시됩니다.

## 에이전트

에이전트는 자체 도구와 제한을 가진 지침 묶음입니다. 기본적으로 Plan에서는 `planner`, Build에서는 `coder`가 답하며, F6은 계획을 항상 `coder`로 실행합니다. Chat은 에이전트를 쓰지 않습니다.

| 에이전트 | 모드 | 도구 | 목적 |
|---|---|---|---|
| `planner` | Plan | 전체 | 단계별 구현 계획을 각 단계에서 바뀌는 파일과 함께 작성합니다. |
| `coder` | Build | 전체 | 변경을 구현하고 프로젝트의 테스트로 확인합니다. |
| `explorer` | Plan | `read`, `grep`, `glob`, `list` | 코드에서 어떤 일이 어디서 어떻게 이루어지는지 `경로:줄`을 들어 답합니다. |
| `reviewer` | Build, 읽기 전용 | `read`, `grep`, `glob`, `list`, `shell` | 커밋되지 않은 Git 변경에서 버그, 보안 위험, `AGENTS.md` 위반을 검토합니다. |
| `packager` | Build | 전체 | Arch Linux 패키징을 관리합니다: `PKGBUILD`, `.SRCINFO`, `makepkg`, `namcap`. |
| `committer` | Build, 읽기 전용 | `read`, `grep`, `glob`, `list`, `shell` | 스테이징된 변경에 대한 Conventional Commit 메시지를 커밋하지 않고 작성합니다. |

F6과 F7로 다룰 계획을 내놓는 것은 `planner`뿐입니다. `reviewer`와 `committer`는 `shell_allow`에 없는 Git 명령마다 먼저 확인을 요청합니다. 예: `git diff`, `git status`.

- `/agent 이름`은 이후 Plan과 Build 턴에 그 에이전트가 답하게 하고 그 모드를 선택합니다. 대화는 에이전트를 저장하며 바닥글의 모드 옆에 표시합니다. 이름 없는 `/agent`는 `planner`와 `coder`로 돌아갑니다.
- `/agents`는 에이전트를 출처와 설명과 함께 나열하고, 현재 에이전트를 표시하며, 쓸 수 없는 프로젝트 파일을 보여 줍니다.
- `#이름 작업`은 메시지 하나를 에이전트에게 보냅니다. 모델은 작업만 받으며, 턴은 에이전트의 모드나 대화의 모드(Chat에서는 Plan)를 씁니다. 프롬프트 맨 앞에서 `#`을 입력하면 에이전트를 제안합니다. 이름이 에이전트가 아니면 메시지는 쓴 그대로 보내집니다.

### 프로젝트 에이전트

`AGENTS.md`가 있는 프로젝트에서 `.agents/agents/이름.md` 파일은 에이전트를 추가하거나 같은 이름의 기본 제공 에이전트를 대체합니다. Ferret은 이 파일을 프로젝트 안에서만, 심볼릭 링크를 따라가지 않고, 최대 32 KiB까지 읽습니다.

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

| 필드 | 값 |
|---|---|
| `name` | 필수. `.md`를 뺀 파일 이름: 라틴 문자, 숫자, `-`, `_`, 최대 64자. |
| `description` | 필수. 한 줄이며, 모델이 작업을 맡길 에이전트를 고를 때 읽습니다. |
| `tools` | `delegate`를 포함한 도구 이름. `[a, b]`, `- `로 시작하는 줄 또는 쉼표로 구분합니다. 없으면 모드의 모든 도구. |
| `mode` | `plan` 또는 `build`. |
| `permission` | `ask`, `auto`, `full` 또는 `read_only`. |
| `model` | Ollama 모델 이름 또는 GGUF 파일의 절대 경로. 없으면 대화의 모델. |
| `max_steps` | 1~1024. |
| `temperature` | 0~5. |

frontmatter 뒤의 텍스트가 에이전트의 지침이며 비워 둘 수 없습니다. 다른 필드는 무시됩니다. 에이전트는 세션이 허용하는 것보다 더 많이 받지 않습니다. `plan` 에이전트는 파일을 바꾸지 않고, Plan 턴은 읽기 전용으로 남으며, `permission`은 `/permissions`의 수준을 더 엄격하게만 만들 수 있습니다. 에이전트가 다른 모델을 쓰면 Ferret이 경고를 표시하고 그 턴을 위해 해당 모델을 불러옵니다.

### 작업 맡기기

`delegate`로 에이전트는 독립적인 작업을 다른 에이전트에게 맡깁니다. 작업을 맡은 에이전트는 대화 없이 시작하며, 자신의 지침과 작업만 받습니다. 호출한 턴과 자신의 파일이 정한 한도 안에서 실행되며, 다시 작업을 맡길 수 없습니다. 그 단계는 호출 아래에 표시되며, Ctrl+T로 펼치지 않으면 마지막 세 개만 보입니다. 승인 요청은 그 에이전트의 이름으로 시작합니다. 호출한 쪽은 최종 답변(최대 2 KiB)과 `edit`, `write`, `delete`로 바뀐 파일을 받습니다. 명령으로 바뀐 파일은 나열되지 않습니다.

## 키보드

| 키 | 동작 |
|---|---|
| Enter | 보내기 |
| Shift+Enter, Alt+Enter, Ctrl+J | 줄 바꿈 |
| ↑ / ↓ | 보낸 프롬프트(모든 대화)입니다. 가장 최근 항목 아래로 가면 입력 중이던 초안이 복원됩니다 |
| Home / Ctrl+A, End / Ctrl+E | 줄의 처음 / 끝 |
| Shift+Tab | Chat / Plan / Build |
| Alt+M | 모델 선택기 |
| Alt+S | 추론 설정 |
| ← | 스레드 센터: Tab으로 상태별 필터, g로 프로젝트별 그룹화. 열기·만들기·삭제는 진행 중인 응답이 끝날 때까지 대기합니다 |
| F2 | 경고: k 유지 · Esc 삭제 · Ctrl+O 복사 |
| F3 | 텍스트 찾기 |
| Ctrl+T | 명령, 도구 출력, 추론 펼치기 |
| PgUp / PgDn | 대화 스크롤 |
| Ctrl+O | 마지막 답변을 Markdown으로 복사 |
| y / n / a / s | 도구 승인 시: 허용, 선택적 사유와 함께 거부, 이 도구 항상 허용, 차례 중지 |
| F6 / F7 | 계획이나 파일 작업 승인 / 거부 |
| Esc | 답변이나 명령 중단 |
| Ctrl+C / Ctrl+C Ctrl+C | 입력 지우기 / 종료 |
| Ctrl+D × 2 | 대화 삭제 |
| ? | 키보드 단축키 |

입력란은 자동으로 줄을 바꾸며 최대 여섯 줄까지 늘어납니다. `/`를 입력해 명령을 필터링하고 Tab으로 완성하세요. 대화에는 서식이 적용된 Markdown이 구문 강조와 함께 표시되며, 코드 울타리와 제목 기호는 그대로 보입니다. Ctrl+O는 코드 울타리와 언어 이름을 포함한 원본 Markdown을 복사합니다.

## 명령

| 명령 | 동작 |
|---|---|
| `/chat`, `/plan`, `/build` | 모드를 선택합니다. |
| `/agent [이름]`, `/agents` | 에이전트에서 설명한 대로 에이전트를 고르거나 나열합니다. |
| `/new`, `/clear` | Chat에서 새 대화를 시작합니다. |
| `/sessions`, `/resume` | 스레드 센터를 엽니다: Tab/Shift+Tab 필터 · g 그룹 · ↑/↓ · Enter · Esc · n 새로 만들기 · Ctrl+D ×2 삭제. |
| `/rename 제목` | 대화 이름을 바꿉니다. |
| `/delete confirm` | 대화를 삭제합니다. |
| `/export 파일` | 대화를 작업 디렉터리에 Markdown으로 저장합니다. 파일이 이미 있으면 안 됩니다. |
| `/retry`, `/regen` | 마지막 답변을 다시 생성합니다. |
| `/edit 텍스트` | 마지막 메시지를 바꾸고 다시 생성합니다. |
| `/system 텍스트` | 대화의 시스템 메시지를 설정합니다. |
| `/compact` | 현재 모델로 이전 차례를 요약합니다. 속도와 컨텍스트를 참고하세요. |
| `/undo` | 마지막 Build 차례가 바꾼 파일을 복원하고 그 차례를 지웁니다. Checkpoints를 참고하세요. |
| `/bench` | 현재 모델의 속도를 측정합니다. Benchmark를 참고하세요. |
| `/model`, `/gguf` | 모델 선택기와 추론 수준 패널을 엽니다. `/gguf`는 GGUF 파일만 보여 줍니다. |
| `/default 모델` | 기본 모델을 저장합니다. |
| `/import 경로` | 절대 경로로 GGUF 파일을 선택기에 추가합니다. |
| `/forget 경로` | 가져온 GGUF를 선택기에서 뺍니다. 파일은 그대로 있습니다. |
| `/inspect 경로` | GGUF 파일의 메타데이터를 보여 줍니다. |
| `/storage 디렉터리` | 모델 디렉터리를 바꿉니다(절대 경로). |
| `/devices` | 런타임 버전, llama.cpp 장치, 메모리를 보여 줍니다. |
| `/set`, `/settings` | 추론 설정(아래 설명). |
| `/permissions` | Build의 권한 수준을 선택합니다. |
| `/cd [디렉터리]` | 작업 디렉터리를 보여 주거나 바꿉니다. |
| `/workspace 디렉터리` | 프로젝트 디렉터리를 새 대화에서 엽니다. |
| `/read 경로` | 프로젝트 파일을 최대 32 KiB까지 보여 줍니다. |

기타 입력:

- `!명령`은 `!pwd`처럼 작업 디렉터리에서 셸 명령을 실행합니다. 출력은 최대 32 KiB까지 명령 아래에 접혀 표시되고, 대화에 저장되어 다음 메시지와 함께 전송됩니다. Esc로 중단할 수 있습니다. Plan에서는 쓸 수 없습니다.
- `@path/to/file`은 프로젝트 파일을 메시지에 첨부합니다.
- `#explorer 작업`은 메시지를 에이전트에게 보냅니다.
- `$example`은 스킬 `.agents/skills/example/SKILL.md`를 사용합니다. 제안은 `AGENTS.md`와 프로젝트의 스킬 폴더에서 가져옵니다.

실행할 때마다 새 대화가 열립니다. 다른 디렉터리의 대화를 다시 열면 Enter로 그 디렉터리로 바꾸고 Esc로 취소합니다.

### Checkpoints

Ferret은 각 Build 차례 전에 프로젝트 파일을 기록하고, 차례가 끝난 뒤 다시 기록합니다. `/undo`는 체크포인트가 남아 있는 가장 최근 차례가 바꾼 파일을 복원하고, 그 차례와 이후 메시지를 대화에서 지웁니다. `/undo`를 반복하면 한 차례씩 더 되돌아갑니다. 차례가 끝난 뒤 편집기 등에서 바뀐 파일은 유지되고 목록에 표시됩니다. Ferret은 대화마다 최근 체크포인트 20개를 보관합니다.

Git 저장소에서 체크포인트는 별도 인덱스로 만든 `refs/ferret/` 아래의 커밋입니다. 사용자의 인덱스, 브랜치, stash는 바뀌지 않습니다. 다른 디렉터리에서는 `.git`, `target`, `node_modules`를 건너뛰고 최대 2000개 파일, 64 MiB를 `$XDG_STATE_HOME/argvus/ferret/checkpoints/`에 복사합니다. 프로젝트 밖에서 명령이 바꾼 파일은 복원되지 않습니다.

### Benchmark

`/bench`는 현재 모델에 같은 프롬프트를 보내 온도 0, 시드 1로 128 토큰을 생성하고 프롬프트 처리 속도와 생성 속도를 보여 줍니다. 각 실행은 모델의 시작 설정과 함께 저장되며, 결과에는 같은 모델의 최근 다섯 번 실행과 속도 변화가 표시되어 `/set` 값을 비교할 수 있습니다.

## 헤드리스 모드

`-p 작업`은 스크립트와 Makefile을 위해 인터페이스 없이 한 차례를 실행합니다.

```bash
argvus ferret -p "커밋하지 않은 변경 사항을 검토해 줘" --agent reviewer --permission read-only
git diff | argvus ferret -p - --mode plan
```

| 옵션 | 값 |
|---|---|
| `-p`, `--prompt` | 작업. `-`는 표준 입력에서 읽습니다. |
| `--agent` | 에이전트 이름. |
| `--mode` | `chat`, `plan`, `build`. 기본값: `build`. |
| `--permission` | `ask`, `auto`, `full`, `read-only`. 기본값: `ask`. |
| `--model` | Ollama 모델 또는 GGUF 절대 경로. 기본값: 저장된 기본 모델. |
| `--workspace` | 프로젝트 디렉터리. 기본값: 현재 디렉터리. |

답변은 표준 출력으로, 도구 호출, 작업을 맡은 에이전트의 단계, 경고는 표준 오류로 나갑니다. 호출을 승인할 사람이 없으므로 확인이 필요한 호출은 거부되고 모델에 그 이유가 전달됩니다. 작업에 필요한 권한은 `--permission`으로 고르세요. 대화는 저장되지 않습니다. 종료 상태는 차례가 답변으로 끝나면 0, 멈추거나 실패하면 1, 옵션이 잘못되었거나 모델이 없으면 2입니다.

## 추론 설정

설정하지 않은 값은 `llama-cli`, `ollama run`처럼 모델과 런타임의 기본값을 따르며 전송되지 않습니다. Ferret은 컨텍스트만 설정하며, 다른 값을 고르지 않으면 채팅은 4096 토큰, Plan과 Build는 8192 토큰입니다.

### /set 명령

```text
/set --temp=0.7 -c=4096            llama.cpp 플래그로 값 설정
/set temperature=0.7 context=4096  또는 설정 이름으로 지정
/set reset --temp                  값 하나 지우기
/set reset all                     전역 값 모두 지우기
/set                               설정 화면 열기
```

모든 값에는 `=`가 필요하며 한 줄에 여러 값을 설정할 수 있습니다. `/set`은 전역 값을 바꾼 뒤 동등한 명령을 보여 줍니다. Ollama 모델에서는 `-c`, `-t`, `-ngl`, `-b`가 각각 `num_ctx`, `num_thread`, `num_gpu`, `num_batch`를 설정합니다. `extra_args`는 줄의 나머지를 받습니다. 예: `/set extra_args=--no-warmup --mlock`.

위치 기반 형식 `/set Vulkan0 3 4 2048 0.7 512 0.95 40 1.1 -`은 계속 동작하지만 더 이상 권장되지 않습니다.

### 설정 화면

`Alt+S`, `/settings` 또는 인수 없는 `/set`으로 설정 화면을 엽니다. 각 줄에는 값, 플래그, 출처(모델 기본값, Ferret 기본값, 전역, 이 모델)가 표시됩니다. 현재 런타임이 쓰지 않는 줄은 흐리게 표시됩니다. 화면 아래에는 동등한 명령이 나옵니다.

| 키 | 동작 |
|---|---|
| ↑ / ↓, PgUp / PgDn, Home / End | 이동 |
| Enter | 값 편집. Enter로 적용, Esc로 취소, 빈 값은 지우기 |
| ← / → | 허용된 값이나 감지한 장치 중에서 선택 |
| Del, Backspace | 값 지우기 |
| Tab | 전역 값과 현재 모델 값 사이 전환 |
| Ctrl+S | 저장 |
| Ctrl+O | 동등한 `llama-server` 명령이나 Ollama 옵션 복사 |
| Esc | 닫기. 저장하지 않은 변경이 있으면 Enter로 버리고 다른 키로 계속 편집 |

모델 값은 해당 모델에서만 전역 값보다 우선합니다. GGUF 모델은 경로로, Ollama 모델은 이름으로 구분합니다.

### 시작 설정(llama.cpp)

`llama-server` 옵션입니다. 바꾸면 다음 메시지에서 `llama-server`가 다시 시작됩니다.

| 설정 | 플래그 | 값 | 의미 |
|---|---|---|---|
| `device` | `--device`, `-dev` | `none` 또는 쉼표로 구분한 이름(예: `Vulkan0`) | 추론에 쓰는 장치. `none`은 CPU만 사용합니다. |
| `gpu_layers` | `-ngl`, `--gpu-layers`, `--n-gpu-layers` | 숫자, `auto`, `all` | GPU에 올리는 모델 레이어. |
| `threads` | `-t`, `--threads` | 1 이상 | 생성에 쓰는 CPU 스레드. |
| `threads_batch` | `-tb`, `--threads-batch` | 1 이상 | 프롬프트를 읽을 때 쓰는 CPU 스레드. |
| `context` | `-c`, `--ctx-size` | 256 ~ 4194304 | 토큰 단위 컨텍스트 크기. 기본값: 채팅 4096, Plan과 Build 8192. |
| `batch` | `-b`, `--batch-size` | 1 이상 | 프롬프트를 읽을 때의 논리 배치 크기. |
| `ubatch` | `-ub`, `--ubatch-size` | 1 이상 | 물리 배치 크기. |
| `flash_attn` | `-fa`, `--flash-attn` | `on`, `off`, `auto` | Flash attention. |
| `cache_type_k` | `-ctk`, `--cache-type-k` | `f32`, `f16`, `bf16`, `f8_e4m3`, `q8_0`, `q4_0`, `q4_1`, `iq4_nl`, `q5_0`, `q5_1` | K 캐시의 데이터 형식. 양자화 형식은 메모리를 덜 씁니다. |
| `cache_type_v` | `-ctv`, `--cache-type-v` | `cache_type_k`와 같음 | V 캐시의 데이터 형식. |
| `load_mode` | `-lm`, `--load-mode` | `auto`, `none`, `mmap`, `mlock`, `mmap+mlock`, `dio` | 모델 파일을 메모리에 불러오는 방식. |
| `extra_args` | — | `llama-server` 인수 | `llama-server`의 기타 옵션. |

### 샘플링 설정(llama.cpp와 Ollama)

이 값은 요청마다 전송되며 다시 시작하지 않고 다음 메시지부터 적용됩니다.

| 설정 | 플래그 | 값 | 의미 |
|---|---|---|---|
| `temperature` | `--temp`, `--temperature` | 0 ~ 5 | 답변의 무작위성. 작을수록 예측하기 쉽습니다. |
| `top_k` | `--top-k` | 0 ~ 100000 | 확률이 가장 높은 k개 토큰 중에서만 고릅니다. 0이면 끕니다. |
| `top_p` | `--top-p` | 0 ~ 1 | 누적 확률이 이 값에 이를 때까지의 상위 토큰 중에서 고릅니다. |
| `min_p` | `--min-p` | 0 ~ 1 | 가장 확률이 높은 토큰 대비 이 비율보다 낮은 토큰을 버립니다. |
| `typical_p` | `--typical`, `--typical-p` | 0 ~ 1 | 국소 전형 샘플링. 1이면 끕니다. |
| `repeat_penalty` | `--repeat-penalty` | 0 ~ 5 | 반복 토큰에 대한 벌점. 1이면 끕니다. |
| `repeat_last_n` | `--repeat-last-n` | -1 이상 | 반복을 검사할 최근 토큰 수. -1은 전체 컨텍스트. |
| `presence_penalty` | `--presence-penalty` | -2 ~ 2 | 이미 나온 토큰에 대한 벌점. |
| `frequency_penalty` | `--frequency-penalty` | -2 ~ 2 | 토큰이 자주 나올수록 커지는 벌점. |
| `seed` | `-s`, `--seed` | 0 ~ 4294967295 | 난수 시드. 같은 시드와 같은 값이면 같은 답변이 나옵니다. |
| `max_tokens` | `-n`, `--n-predict`, `--predict` | 1 이상, 컨텍스트보다 작은 값 | 답변의 최대 길이. Ollama에는 `num_predict`로 전송됩니다. |

### Ollama 설정

| 설정 | 플래그 | 값 | 의미 |
|---|---|---|---|
| `num_ctx` | Ollama 모델의 `-c` | 256 ~ 4194304 | 컨텍스트 크기. 기본값: 채팅 4096, Plan과 Build 8192. |
| `num_gpu` | Ollama 모델의 `-ngl` | -1 이상 | GPU에 올리는 레이어. |
| `num_thread` | Ollama 모델의 `-t` | 1 이상 | CPU 스레드. |
| `num_batch` | Ollama 모델의 `-b` | 1 이상 | 프롬프트를 읽을 때의 배치 크기. |
| `keep_alive` | — | `5m`, `1h`, `0`, `-1` 같은 기간 | Ollama가 모델을 불러온 상태로 두는 시간. `-1`은 계속 유지합니다. |

### 에이전트 설정 (Plan과 Build)

| 설정 | 플래그 | 값 | 의미 |
|---|---|---|---|
| `max_steps` | — | 1~1024 | Plan 또는 Build 한 차례에서 모델이 진행할 수 있는 단계 수. 기본값: 16. |

모델이 같은 도구 호출을 같은 인수로 세 번째 요청할 때도 차례가 멈춥니다.

### 셸 설정 (Build)

이 값은 전역 설정이며 모델별로 바꿀 수 없습니다.

| 설정 | 플래그 | 값 | 의미 |
|---|---|---|---|
| `shell_allow` | — | 쉼표로 구분한 명령(예: `cargo check, cargo test, git status, git diff`) | 확인 없이 샌드박스에서 실행되는 명령. 자동에서는 네트워크와 함께, 읽기 전용에서는 보통 확인을 받는 명령이라도 실행됩니다. 명령의 첫 단어들이 항목과 같고 `;`, `&`, `\|`, `>`, `<`, 백틱, `$(`를 포함하지 않으면 일치합니다. 기본값은 비어 있습니다. |
| `ro_binds` | — | 쉼표로 구분한 디렉터리(예: `~/.cargo/bin, ~/.rustup`) | 샌드박스의 같은 경로에 읽기 전용으로 마운트되는 디렉터리. `~/`는 홈 디렉터리입니다. 그중 `bin` 디렉터리는 `PATH` 앞쪽에 놓입니다. |

`/set`에서 목록은 다음 설정 전까지의 단어를 받습니다. 예: `/set shell_allow=cargo check, cargo test`.

### Ferret이 관리하는 인수

Ferret은 항상 모델, `--host 127.0.0.1`, 빈 포트, 무작위 API 키, `--offline`, `--no-webui`, `--jinja`, `--parallel 1`, `--no-context-shift`로 `llama-server`를 시작합니다. `extra_args`는 서버를 네트워크에 여는 옵션, 웹 UI·도구·에이전트를 켜는 옵션, 다른 모델을 불러오는 옵션(`--host`, `--port`, `--api-key`, `-m`, `-hf` 등)을 거부합니다. `-c`처럼 전용 설정이 있는 옵션은 그 설정 이름과 함께 거부됩니다.

### 추론

| 설정 | 플래그 | 값 | 의미 |
|---|---|---|---|
| `effort` | — | `off`, `on`, `low`, `medium`, `high` | Ollama와 llama.cpp의 추론 수준. 설정의 추론 그룹에서 바꾸거나 `/set effort=high`로 설정합니다. `reasoning`과 `think`는 별칭으로 인식됩니다. |

`qwen3`처럼 추론하는 모델은 답변하기 전에 추론 과정을 먼저 스트리밍합니다. Ferret은 이를 흐린 블록 "생각 중…"에 마지막 여섯 줄까지 실시간으로 보여 줍니다. 답변이 시작되면 블록은 "생각 · N줄 · Ctrl+T" 한 줄로 접히고, Ctrl+T로 펼칠 수 있습니다. Ferret은 추론을 저장하지 않으며 모델에 다시 보내지도 않습니다. Plan과 Build는 단계마다 이를 보여 주고, 위임된 에이전트의 추론은 계속 숨겨집니다. Ollama 모델에서 더 빠른 답변을 원하면 `/set effort=off` 또는 설정(Alt+S)에서 추론을 끄세요. 헤드리스 모드에서는 모델이 추론을 시작하면 표준 오류에 "생각 중…" 알림을 쓰며, 추론 내용 자체는 출력되지 않습니다.

추론 수준을 받는 모델을 고르면 "{model}의 추론 수준 선택" 패널이 열립니다. Enter는 그 수준을 모든 대화에서 쓸 모델 기본값으로 저장하고, 현재 대화에만 적용한 선택은 지웁니다. `s`는 현재 대화에서만 수준을 쓰며, 대화와 함께 저장되고 다시 열어도 유지됩니다. Esc는 모델 목록으로 돌아갑니다. "(기본값)"은 모델 고유의 기본값, "(현재)"는 사용 중인 수준을 표시합니다. 추론 제어가 없는 모델은 바로 선택됩니다. 수준은 모델에 따라 다릅니다. gpt-oss는 낮음, 보통(기본값), 높음을 받고, qwen3 같은 추론 모델은 끄기와 켜기(기본값 켜기)를 받으며, 다른 모델에는 아무것도 보내지 않습니다. 모델이 받지 않는 수준은 조정됩니다. 켜기는 모델의 기본 수준이 되고, gpt-oss의 끄기는 낮음이 되며(gpt-oss는 추론을 끌 수 없음), 끄기/켜기 모델의 수준은 켜기가 됩니다. 적용되는 값은 대화의 선택, 모델 설정, 전역 설정 순서입니다.

### 속도와 컨텍스트

답변마다 상태 줄에 `llama-cli`와 같은 형식의 `[ Prompt: … t/s | Generation: … t/s ]`와 사용 중인 컨텍스트가 표시됩니다. 대화가 컨텍스트에 더 이상 들어가지 않으면 Ferret은 가장 오래된 차례를 요청에서 빼고 경고를 보여 줍니다. 저장된 대화에는 그대로 남습니다. 답변용으로 `max_tokens` 또는 컨텍스트의 4분의 1을 남겨 둡니다.

Plan과 Build에서 Ferret은 먼저 가장 오래된 도구 결과를 모델이 다시 읽는 방법을 알려 주는 짧은 메모로 바꾸고, 가장 최근 결과는 그대로 둡니다. 그다음에야 차례를 뺍니다. 컨텍스트를 설정하지 않으면 Plan과 Build는 8192 토큰을 사용합니다. 직접 설정한 8192 토큰 미만 값은 Plan과 Build에서 경고가 표시되며, Alt+S로 설정을 열어 늘릴 수 있습니다.

`/compact`는 마지막 두 차례를 뺀 모든 차례를 현재 모델에 요약하게 합니다. 이후 요청은 그 차례 대신 요약을 보내며, `/compact`를 다시 실행하면 요약이 확장됩니다. 저장된 대화에는 모든 메시지가 남습니다. 요약된 메시지를 편집하거나 다시 생성하면 요약이 지워집니다.

## 권한

`/permissions`로 Build가 할 수 있는 일을 정합니다:

- **확인**: 네트워크 접근과 프로젝트 밖 접근을 확인합니다. 명령은 네트워크 없는 Bubblewrap 샌드박스에서 실행됩니다.
- **자동**: 확인과 같으며, `shell_allow`의 명령을 네트워크와 함께 확인 없이 실행합니다.
- **전체 접근**: 확인 없이 사용자 계정으로 Build 도구를 직접 실행합니다. 단, 작업 디렉터리 밖의 파일은 제외합니다.
- **읽기 전용**: 파일 변경과 명령을 확인합니다. 명령에서는 프로젝트가 읽기 전용으로 보이며, `shell_allow`의 명령은 확인 없이 실행됩니다.

파일 삭제, 변경된 파일 덮어쓰기, 작업 디렉터리 밖의 모든 파일은 항상 확인을 받습니다. 승인할 때 y 또는 F6은 허용, n은 거부하고 모델이 읽을 사유를 입력하게 합니다(Enter로 전송, F7은 사유 없이 거부). a는 다른 대화를 시작하거나 열거나 작업 디렉터리를 바꿀 때까지 같은 도구를 같은 이유로 허용하고, s는 차례를 멈춥니다. 샌드박스에서 홈 디렉터리는 `ro_binds` 디렉터리 외에는 비어 있고, Cargo는 임시 `CARGO_HOME`을 사용하며, `/etc/ssl`과 `/etc/ld.so.cache`를 사용할 수 있습니다. 편집이나 파일 교체를 승인할 때는 변경 내용이 최대 40줄의 diff로 표시됩니다. 대화에서 파일을 편집할 때는 작업과 파일 경로만 표시되며 Ctrl+T로 도구 결과를 볼 수 있습니다. 작업 디렉터리를 바꾸면 권한이 확인으로 돌아갑니다.

## 파일과 설정

- 대화, 프롬프트 기록(최근 1000개), `/bench` 결과(SQLite): `$XDG_DATA_HOME/argvus/ferret/history.sqlite3`(`~/.local/share/argvus/ferret/history.sqlite3`).
- Git 밖의 체크포인트: `$XDG_STATE_HOME/argvus/ferret/checkpoints/`(`~/.local/state/argvus/ferret/checkpoints/`).
- 프로젝트 훅: `AGENTS.md`가 있는 프로젝트의 `.agents/hooks.json`.
- 관리 모델: `$XDG_DATA_HOME/argvus/ferret/models/`.
- ARGVUS 설정: `~/.config/argvus/config/extensions.json`의 `ferret`:
  - `default_model`: 시작할 때 선택되는 모델
  - `model_directory`: 모델 디렉터리
  - `inference`: 전역 추론 설정
  - `models`: 모델별 값
  - `shell`: 셸 설정인 `allow`와 `ro_binds`
  - `mcp`: MCP 서버. 각각 `command`, `args`, `env`, `enabled`를 가집니다

이전 버전에서 저장한 설정은 다음 시작 때 변환됩니다. 이전 기본값과 같은 값은 지워지고 모델의 기본값이 적용됩니다. `$XDG_DATA_HOME/argvus/prompt`의 데이터는 `$XDG_DATA_HOME/argvus/ferret`로 옮겨집니다.

## 문제 해결

- **Ferret이 `argvus-ai`가 필요하다고 알릴 때**: `sudo pacman -S argvus-ai`로 설치하세요.
- **`llama-server --list-devices`에 GPU가 없을 때**: `ggml-vulkan`과 GPU용 Vulkan 드라이버를 설치하고 `vulkaninfo --summary`로 확인하세요.
- **`llama-server`가 시작되지 않거나 메모리가 부족할 때**: `-ngl`이나 컨텍스트(`-c`)를 줄이거나 `-ctk=q8_0 -ctv=q8_0`을 사용하세요. `--device=none`은 CPU에서 실행합니다.
- **Ollama 모델이 선택기에 없을 때**: `ollama pull`로 내려받고 `ollama --version`으로 Ollama가 0.40 이상인지 확인하세요.
- **마지막 메시지가 컨텍스트를 넘는다고 알릴 때**: `-c`로 컨텍스트를 늘리거나 메시지를 줄이세요.
