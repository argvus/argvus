# ARGVUS Ferret

ARGVUS Ferret는 GGUF 및 Ollama 모델을 사용하는 로컬 채팅 앱입니다. 실행기와 AI 메뉴에서 사용하려면 선택 패키지 `argvus-ai`를 설치하세요.

```bash
argvus ferret
argvus ferret --workspace /path/to/project
```

```text
/models
```

`Enter` 보내기 · `Shift+Enter` 줄 바꿈 · `F2` 경고 · `?` 단축키 · `← / /resume` 대화.

시작할 때마다 새 대화가 열립니다. `/sessions`로 대화를 다시 엽니다. 디렉터리 변경은 Enter로 확인하고 Esc로 취소합니다.

- 작업 디렉터리 — `/cd ../` · `!pwd`
- 대화 삭제 — `/sessions` → `Ctrl+D` → `Ctrl+D`
- 입력 기록 — `↑` / `↓`
- 지우기 / 종료 — `Ctrl+C` / `Ctrl+C Ctrl+C`
- `.agents/skills/example/SKILL.md` → `$example`

`/`를 입력해 명령을 필터링하고 Tab으로 완성하세요. `!pwd` 같은 명령은 로컬 셸에서 실행됩니다. 출력은 최대 32 KiB까지 대화에 저장되며 다음 메시지와 함께 모델로 전송됩니다. Esc로 중단할 수 있습니다.

입력란은 자동으로 줄을 바꾸며 최대 여섯 줄까지 표시합니다. 계획 중에는 경고 옆에 Plan이 표시됩니다. Shift+Tab으로 모드를 전환합니다.

`?` → `Ctrl+T` · `F3` · `PgUp` / `PgDn` · `@path/to/file` · `Alt+M` (`/models`)

화면 아래 모델 목록에서 점은 현재 모델을 나타냅니다. 오른쪽 열에는 사용 가능한 GGUF 메타데이터 또는 Ollama 정보가 표시됩니다.

명령 출력은 접혀 있으며 Ctrl+T로 펼칩니다. 스킬 제안은 프로젝트의 AGENTS.md와 스킬 폴더를 사용합니다.

대화에는 서식이 적용된 Markdown이 표시되며 지원하는 언어의 코드는 구문이 강조됩니다. `Ctrl+O`를 누르면 코드 울타리와 언어 이름을 포함한 원본 Markdown이 복사됩니다.

Plan에서는 파일을 읽을 수 있습니다. F6을 누르면 Build에서 계획을 실행하고 파일을 생성하거나 편집합니다. Ctrl+T로 결과를 확인합니다.

파일 삭제 / 변경된 파일 덮어쓰기 → `F6` 승인 · `F7` 거부.

`/sessions` · 세션 정보 · ↑/↓ · Enter · Esc · n · Ctrl+D ×2.

`F2` — 경고. k 유지 · Esc 삭제 · Ctrl+O 복사.

`/permissions` — 권한

- **묻기** — 네트워크 및 외부 접근 확인.
- **자동** — 사전 정의된 네트워크 요청 허용.
- **전체 접근** — 확인 없이 Build 도구 실행.
- **읽기 전용** — 파일 변경 확인.

파일 편집 시 작업과 파일 경로만 표시됩니다.

## 세션 및 설정

새 세션은 Build에서 시작합니다. Plan은 파일을 읽고 Markdown 계획을 제시합니다.

- 세션 (SQLite) — `$XDG_DATA_HOME/argvus/ferret/history.sqlite3` (`~/.local/share/argvus/ferret/history.sqlite3`).
- 관리 모델 — `$XDG_DATA_HOME/argvus/ferret/models/`.
- ARGVUS 공유 설정 — `~/.config/argvus/config/extensions.json` → `ferret.default_model`, `ferret.model_directory`, `ferret.inference`.

`$XDG_DATA_HOME/argvus/prompt` → `$XDG_DATA_HOME/argvus/ferret`.
