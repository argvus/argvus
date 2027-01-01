---
title: 명령 줄
description: argvus 명령어, 그 하위 명령어들, 키 바인딩을 위해 유지되는 플래그, 그리고 각각이 실행되는 위치.
---
`/usr/bin/argvus`는 ARGVUS의 공용 진입점입니다. 이것은 `argvus-cli` 크레이트로 빌드된 하나의 Rust 프로그램입니다. 각 하위 명령어는 해당 프로그램 내에서 실행되거나, commands 디렉토리의 도우미 실행 파일을 실행하거나, 패키지화된 스크립트를 실행합니다.

사용 중인 버전과 함께 설치된 목록은 `argvus --help`를 실행하세요. 하위 명령어는 선행 `--` 없이 작성됩니다. `--` 형식은 키 바인딩이나 데스크탑 항목에서 사용하는 경우에만 유지됩니다.

## 각 명령어의 실행 위치

- **프로세스 내:** 명령어는 워크스페이스의 라이브러리이며 `argvus` 내에서 실행됩니다. 별도의 실행 파일은 존재하지 않습니다. 이들은 `config`, `theme`, `i18n`, `keys`, `gpg`, `projects`, `ssh`, `terminal`, `system-monitor`, `network`, `bluetooth`, `focus status`, `widget-telemetry`, `tui-terminal`, `sensors` 및 `setup`입니다.
- **도우미:** argvus 패키지에 의해 설치되는 `/usr/lib/argvus/commands/`의 별도 실행 파일입니다. 이는  `argvus` `control-center`(터미널 애플리케이션), `argvus-du`(`argvus du`로 시작) 및 GTK 4 애플리케이션 `taskbar-calendar`, `removable-devices`, `focus` 및 `clock`입니다.
- **전용 실행 파일:** `/usr/lib/argvus/commands/`에 다른 패키지가 설치하는 실행 파일입니다. `argvus`만 시작합니다. 여기에는 `session`, `start`, `tty`, `sessionctl`, `launcher`, `snippets`, `git`, `app-profiles-yazi-keymap`, `notifications`, `displayctl`, `firewall`, `accounts`, `taskbar-actions` 및 `greeter-*` 진입점.
- **스크립트:** `/bin/sh`로 실행되는 패키지된 셸 스크립트입니다. 아래 나열된 Hyprland 스크립트 명령은 다음과 같습니다.

`ARGVUS_COMMANDS_DIR`는 테스트 및 `DESTDIR` 검사를 위해 명령 디렉터리를 변경합니다. 찾을 수 없는 개인 실행 파일은 `PATH`에서 조회됩니다.

## 애플리케이션당 창 하나

대부분의 ARGVUS 애플리케이션은 창 하나만 유지합니다. 다시 실행해도 두 번째 창은 열리지 않습니다. 창이 이미 열려 있으면 Hyprland가 그 창에 포커스를 주고(다른 워크스페이스에 있으면 그곳으로 전환합니다), 새 명령은 아무것도 열지 않고 끝납니다. 다음에 적용됩니다:

- `argvus launcher`, `clipboard`, `snippets`, `calculator`, `wallpapers`, `ai-agents`, `weather --tui`로 시작하는 터미널 선택기;
- GTK 오버레이 `argvus clipboard --gui`와 `argvus weather --gui`. 이들은 자체 워크스페이스가 없는 layer-shell 오버레이이므로 두 번째 호출은 아무 작업도 하지 않습니다. 복사본을 열지도, 첫 번째 창을 닫지도 않습니다. `argvus weather-location`에는 자체 잠금이 있습니다;
- `argvus control-center`와 `argvus game-snake`;
- 독립 패키지 `argvus-connect`, `argvus-todo`, `argvus-backup`, `argvus-wellness`. 각자의 저장소에서 같은 규칙을 적용합니다.

`argvus viewer`는 이 목록에 없습니다. 호출할 때마다 새 프로세스가 시작되고 새 창이 열립니다. `argvus files`도 호출할 때마다 새 창이 열립니다.

Hyprland 밖에서는 창을 찾을 수 없으므로 `$XDG_RUNTIME_DIR`의 잠금 파일 `argvus-<name>.lock`(설정되지 않은 경우 `/tmp`)이 결정합니다.

예외: `argvus ferret`은 여러 창을 열 수 있습니다. `argvus terminal`, `argvus spf`, `argvus yazi`는 창 하나로 제한되지 않습니다.

## 하위 명령

| 명령 | 실행 | 메모 |
| --- | --- | --- |
| `argvus config ...` | 진행 중 | 구성 모델 및 도구. `theme-switch` 및 `effects-toggle`에서도 접근 가능. |
| `argvus theme ...` | 진행 중 | `apply ID`는 테마 전환기(`theme-switch`와 동일). 테마 빌드: 설치된 테마 `list`, 설치된 템플릿에 대한 테마 `check DIRECTORY`, `render ID [--variant sticky\|spaced] [--accent #RRGGBB] [--output DIRECTORY]`. [외관 및 테마](/docs/developer-guide/subsystems/appearance-and-themes/) 참조. |
| `argvus i18n ...` | 진행 중 | 번역: `get DOMAIN KEY [name=value...]`, `locale`, `list`, `validate [LOCALE]`. |
| `argvus keys ...` | 진행 중 | SSH 키 관리자. `gpg`는 GPG 하위 명령어의 별칭. |
| `argvus gpg ...` | 진행 중 | GPG 키: `list`, `status`, `generate`, `export-public`, `export-private`, `import`, `import-private`, `delete`, `edit`, `keyserver`. |
| `argvus projects ...` | 진행 중 | 프로젝트 선택기. ARGVUS Projects에서 선택한 인터페이스로 열립니다(`--gui` 또는 `--tui`로 한 번만 선택). |
| `argvus ssh ...` | 진행 중 | SSH 호스트 선택기. ARGVUS SSH에서 선택한 인터페이스로 열립니다: `[--gui\|--tui]`, `open HOST`, `list`. `list`를 제외하고 SSH 서비스(`sshd.service` 또는 `sshd.socket`)가 실행 중이어야 합니다. |
| `argvus terminal ...` | 진행 중 | ARGVUS 터미널 프로파일. |
| `argvus system-monitor ...` | 진행 중 | btop 시스템 모니터; `--gpu`은 GPU 전용 박스를 선택하고, `--panel [--cpu|--mem|--gpu]`은 이를 ARGVUS TUI 셸에 내장합니다. |
| `argvus du` | 도우미(터미널 애플리케이션) | 전용 Kitty 창에서 ARGVUS 디스크 사용량 분석기를 열고 ncdu를 실행합니다. |
| `argvus network ...` | 진행 중 | NetworkManager 상태 및 제어(`networkctl`는 별칭으로 유지). |
| `argvus bluetooth ...` | 진행 중 | Bluetooth 상태 및 제어(`bluetoothctl`는 별칭으로 유지). |
| `argvus widget-telemetry block ...` | 진행 중 | Taskbar 텔레메트리 블록. 이는 바(bar)의 주요 경로입니다. |
| `argvus widget-telemetry toggle ...` | 진행 중 | 텔레메트리 블록을 켜고 끄며, 순서를 변경합니다. |
| `argvus game-snake` | 개인 실행 파일 | 독립 프로젝트 `argvus-game-snake`의 터미널 스네이크 게임으로, 선택적 패키지입니다. 터미널 외부에서 실행하면 하나가 열립니다. |
| `argvus connect` | 개인 실행 파일 | ARGVUS Connect, 읽기 및 쓰기 권한이 있는 폴더로 제공하는 Google 드라이브. 독립 패키지 `argvus-connect`에서 제공되며 선택적 패키지입니다. 설치되어 있지 않으면 명령이 중단되고 설치 방법을 보여 줍니다(`sudo pacman -S argvus-connect`). 형식: `argvus connect [--gui\|--tui\|status\|login\|logout\|mount\|unmount\|sync]`. |
| `argvus todo` | 개인 실행 파일 | ARGVUS TODO, 로컬 우선 작업 관리자(프로젝트, 섹션, 작업). GTK 창과 TUI를 제공하며, 독립 패키지 `argvus-todo`에서 제공되는 선택적 패키지입니다. 설치되어 있지 않으면 명령이 중단되고 설치 방법을 보여 줍니다(`sudo pacman -S argvus-todo`). 형식: `argvus todo [--gui\|--tui\|quick-add\|backup\|backups\|verify\|restore\|export-json\|import-json]`. 모든 인수는 변경 없이 전달됩니다. |
| `argvus backup` | 개인 실행 파일 | ARGVUS Backup, restic 기반 백업 도구. GTK 창과 TUI를 제공하며, 독립 패키지 `argvus-backup`에서 제공되는 선택적 패키지입니다. 설치되어 있지 않으면 명령이 중단되고 설치 방법을 보여 줍니다(`sudo pacman -S argvus-backup`). 형식: `argvus backup [--gui\|--tui\|quick\|presets\|run\|snapshots\|restore\|status]`. 모든 인수는 변경 없이 전달됩니다. |
| `argvus wellness` | 개인 실행 파일 | ARGVUS Wellness, 눈 휴식, 물 마시기, 움직임을 알려 주는 알림 도구. GTK 창과 TUI를 제공하며, 독립 패키지 `argvus-wellness`에서 제공되는 선택적 패키지입니다. 설치되어 있지 않으면 명령이 중단되고 설치 방법을 보여 줍니다(`sudo pacman -S argvus-wellness`). 형식: `argvus wellness [--gui\|--tui\|status\|hydration\|break\|done\|snooze\|skip\|pause\|resume\|stats]`. 모든 인수는 변경 없이 전달됩니다. |
| `argvus viewer` | 개인 실행 파일 | ARGVUS Viewer, GTK 창으로 이미지와 PDF를 보는 뷰어. 독립 패키지 `argvus-viewer`에서 제공되며, `argvus`가 의존성으로 함께 설치합니다. 설치되어 있지 않으면 명령이 중단되고 설치 방법을 보여 줍니다(`sudo pacman -S argvus-viewer`). 형식: `argvus viewer [--fullscreen] [--slideshow] [--page NUMBER] [PATH...]`. 모든 인수는 변경 없이 전달됩니다. |
| `argvus files` | 개인 실행 파일 | ARGVUS Files, GTK 4 창으로 동작하는 파일 관리자. 독립 패키지 `argvus-files`에서 제공되며, `argvus`가 의존성으로 함께 설치합니다. 설치되어 있지 않으면 명령이 중단되고 설치 방법을 보여 줍니다(`sudo pacman -S argvus-files`). 형식: `argvus files [--select] [--split] [PATH...]`. 모든 인수는 그대로 전달됩니다. |
| `argvus wallpapers [--gui\|--tui]` | 디스패처 → GTK 창 또는 터미널 갤러리 | ARGVUS Wallpapers, 배경화면 갤러리입니다. 옵션이 없으면 애플리케이션 인터페이스에서 ARGVUS Wallpapers에 선택된 인터페이스를 엽니다(기본값은 터미널 갤러리). `--tui`는 터미널 갤러리를, `--gui`는 GTK 창을 한 번만 엽니다. |
| `argvus firewall` | 개인 실행 파일 | ARGVUS Firewall, 이 컴퓨터의 방화벽. GTK 창과 TUI를 제공하며 `argvus-firewall` 패키지에서 제공됩니다. 명령을 생략하면 ARGVUS Firewall에 선택된 인터페이스를 엽니다. 형식: `argvus firewall [--gui\|--tui]`, `on [--yes]`, `off`, `status [--json]`, `rules`, `apply FILE [--yes]`, `export`. |
| `argvus control-center [page]` | 도우미 (터미널 응용 프로그램) | 제어 센터를 열거나 이미 열려 있는 창에 포커스를 맞춥니다. |
| `argvus welcome [--if-needed]` | 디스패처 → 제어 센터 | 제어 센터 내 통합된 환영 페이지를 엽니다. `--if-needed`는 사용자별 진행 기록에서 환영 화면이 이미 표시되었거나 완료되었거나 닫힌 경우를 제외하고 한 번 열립니다. |
| `argvus taskbar-calendar [args]` | GTK 4 응용 프로그램 | 기본값은 `toggle`입니다. |
| `argvus removable-devices [args]` | GTK 4 응용 프로그램 | 기본값은 `menu`입니다. |
| `argvus focus [--toggle] [--start\|--pause] [--x X --y Y] [--bar-bottom PX --bar-right PX]` | GTK 4 응용 프로그램 | ARGVUS 포커스 팝업. 세션당 한 인스턴스. |
| `argvus focus status --taskbar [--follow]` | 진행 중 | Focus 작업 표시기(태스크바)를 Taskbar JSON으로 내보냅니다; `--follow`는 GTK를 로드하지 않고 변경 사항을 스트리밍합니다. |
| `argvus capture ...` | 비공개 실행 파일 | 스크린샷, 화면 녹화, 텍스트 읽기, 캡처 기록. 아래 ARGVUS Capture 항목을 보세요. |
| `argvus clock [--toggle] [--background] [--page PAGE] [--x X --y Y] [--bar-bottom PX --bar-right PX]` | GTK 4 애플리케이션 | ARGVUS 시계 팝업. 세션당 한 인스턴스; `--background`는 팝업 없이 알람을 활성 상태로 유지합니다. |
| `argvus loading-theme ...` | `splash`를 `/usr/lib/argvus/loading-theme/splash`로 패키징 | 직접 세션 다시 로드의 오버레이; 테마 전환에는 사용하지 않습니다. |
| `argvus session`, `start`, `tty`, `sessionctl` | 개인 실행 파일 | 세션 진입점 및 세션 컨트롤러. |
| `argvus greeter`, `greeter-session`, `greeter-tui`, `greeter-setup` | 개인 실행 파일 | 그리터 진입점. |
| `argvus accounts` | 개인 실행 파일 | 계정 도구. |
| `argvus launcher`, `snippets`, `git` | 비공개 실행 파일 | 실행기 및 선택 도구. |
| `argvus tui-terminal` | 프로세스 내 | TUI 애플리케이션용 터미널 래퍼. |
| `argvus sensors` | 프로세스 내 | `sensors -j`에서 실시간 온도 개요. |
| `argvus virtualization [environment]` | 프로세스 내 | 이 머신의 하이퍼바이저를 표시합니다. 물리 하드웨어에서는 `none`입니다. `environment`는 가상 머신용 세션 변수를 표시합니다(`ARGVUS_VIRTUALIZATION`, `ARGVUS_VM_RENDERER`, `AQ_NO_MODIFIERS` 및 소프트웨어 렌더링 시 `LIBGL_ALWAYS_SOFTWARE`, `ARGVUS_LOW_POWER`). [가상 머신](/docs/user-guide/virtual-machines/)을 참조하십시오. |
| `app-profiles-yazi-keymap` | 비공개 실행 파일 | 키맵 도우미. |
| `argvus notifications`, `displayctl`, `taskbar-actions` | 비공개 실행 파일 | 알림, 디스플레이 및 작업 표시줄 동작. |
| `argvus setup [options]` | 프로세스 내 | 패키지된 기본값을 사용자 구성에 복사합니다. 아래 참조. |

알림 표시기는 `argvus notifications taskbar --follow`로 Dunst의 방해 금지 모드를 확인합니다. 이벤트 기반 모니터링을 사용할 수 없으면 작업 표시줄은 2초마다 기존 상태 명령을 실행합니다.

녹화 표시기는 `argvus capture video status --taskbar --follow`에서 상태를 받으며, 변경될 때마다 JSON 한 줄을 받습니다. 이벤트 감시를 사용할 수 없으면 작업 표시줄이 `argvus capture video status`를 매초 실행합니다.

인수는 공백과 빈 값을 포함하여 변경 없이 전달됩니다. 표준 입력, 출력, 오류, 신호 및 종료 상태는 실행되는 명령에 속합니다. 알 수 없는 이름은 `argvus --help`를 실행하라는 힌트와 함께 실패합니다. 프로세스 내에서 실행되는 명령은 유효하지 않은 UTF-8 인수를 전달된 값으로 바꾸지 않고 거부하며(종료 상태 2), 별도의 프로그램을 실행하는 명령은 바이트를 변경 없이 받습니다.

## 플래그 및 별칭

이 이름들은 키바인딩, 데스크톱 항목 및 이전 스크립트가 계속 작동하도록 존재합니다. 새 코드에서는 서브커맨드 형태를 사용하는 것이 좋습니다.

| 플래그 또는 별칭 | 동일한 의미 |
| --- | --- |
| `--control-center`, `--about`, `--default-apps` | `control-center` (`about` 및 `apps` 페이지 포함) |
| `--printers`, `argvus printers` | `control-center printers` |
| `--displays`, `--monitors` 페이지 | `control-center displays` |
| `--network-interfaces` | `control-center network interfaces` |
| `--system-monitor`, `--terminal`, `--game-snake` | `system-monitor`, `terminal`, `game-snake` |
| `--calendar`, `--removable-devices`, `--storage` | `taskbar-calendar`, `removable-devices` |
| `--focus`, `--clock` | `focus`, `clock` |
| `--spf`, `--superfile` | 파일 관리자(`spf`) |
| `--yazi`, `--yazy` | 파일 브라우저(`yazi`) |
| `--setup` | `setup` |
| `--start-desktop` | `tty` 시작(인수가 전달되지 않음) |
| `--version`, `-V`, `version` | `ARGVUS <version>`를 인쇄합니다 |
| `help`, `--help`, `-h` | 사용법을 인쇄합니다 |
| `networkctl`, `bluetoothctl` | `network`, `bluetooth` |
| `widget-telemetry-toggle`, `widget-telemetry-block` | `widget-telemetry toggle`, `widget-telemetry block` |
| `theme-switch` | `config theme-apply` |
| `effects-toggle` | `config effects` |

제어 센터는 레거시 페이지 플래그를 첫 번째 인수로 받아들이고 이를 페이지 이름에 매핑합니다. 예: `--apps`는 `apps`가 되고, `--keyboard-layout`는 `locale`가 되고, `--hostname`는 `system`가 됩니다.

## Hyprland 스크립트 명령어

이들은 패키지로 제공되는 스크립트를 실행하며 Hyprland 구성에서 사용됩니다:

`scratchpad`, `spaces-switch`, `toggle-sidebar`, `brightness-switch`, `toggle-mode`, `keep-awake [status|status-json|on|off|toggle]`, `hypr-power-menu`.

`argvus hypr-screenshot`는 `argvus capture`의 이전 이름이며, 옵션은 `argvus capture`로 변환됩니다. 사용자 구성의 `hypr-screenshot.sh` 사본은 이 경로만 대체합니다. 아래 ARGVUS Capture 항목을 보세요.

사용자의 구성에 있는 스크립트는 패키지화된 스크립트를 덮어씁니다. 조회 순서는 hyprland. 검색 순서: 사용자의 구성 복사본, 그 다음 ARGVUS 데이터 복사본, 그 다음 상태 복사본, 그 다음 생성된 복사본, 그 이후에야  `hyprland.lua` `/usr/share/argvus` 아래의 패키지 파일이 적용됩니다.

## ARGVUS Emoji

`.desktop`: `/usr/share/applications/argvus-emoji.desktop` · `Exec=argvus emoji-picker` · `Icon=argvus-emoji`.

`argvus emoji-picker` (`Super + .`). ←↑↓→  Tab   / 이름 또는 키워드로 검색   Enter 삽입   Ctrl+C 복사   Ctrl+D 즐겨찾기   Esc.

선택기는 전체 탭에서 열립니다. 좌우 방향키로 카테고리를 바꿉니다. 터미널 버전(`--tui`)에서는 Tab으로 목록, 삽입, 복사, 즐겨찾기 사이를 순환하며 초점을 옮기고, Shift+Tab으로 거꾸로 이동합니다. Enter는 초점이 있는 버튼을 실행하고, 목록에서는 이모지를 삽입합니다. 버튼에 초점이 있을 때는 좌우 방향키로 피부색을 고릅니다. 상하 방향키로 이모지 목록을 탐색합니다.

## 예시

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
## 설정

`argvus setup`는 `/usr/share/argvus/<app>`에서 `~/.config/argvus/data/<app>`로 패키지된 기본값을 복사하여 사용자가 이를 커스터마이즈할 수 있도록 합니다. 패키지된 파일을 편집하지는 않습니다.

```sh
argvus setup --copy <app>          # copy one packaged app
argvus setup --copy-all            # copy every packaged app directory
argvus setup --copy <app> --force  # back up the existing destination first
argvus setup --copy <app> --dry-run
```
이미 존재하는 대상은 `--force`가 제공되지 않는 한 보고되고 그대로 둡니다. `--force`가 주어지면, 기존 디렉터리는 복사 전에 `<name>.bak-<timestamp>`로 이름이 바뀝니다.

`argvus` 앱은 특별합니다: 패키지된 디렉터리의 내용을 구성 루트에 복사합니다. 구성 루트는 설정이 실행될 때 이미 존재하기 때문에, 현재 코드에서는 `--copy argvus`가 `--force`를 필요로 합니다.

설정은 어떤 것도 변경하기 전에 모든 옵션을 검증합니다. 잘못된 앱 이름(비어있거나, `.`로 시작되거나, `/`를 포함하는 경우)은 거부됩니다.

## 세션 및 재로드

`SUPER + SHIFT + R`는 `argvus sessionctl reload`를 실행합니다. 세션 컨트롤러는 생성된 구성을 적용하고 자신이 소유한 구성 요소만 재시작합니다. 홈 디렉터리에 `/usr/share/argvus`를 복사하지 않으며, 잘못된 JSON 파일을 교체하지도 않습니다.

## 야간 조명

데스크탑 및 입력 > 디스플레이 > 나이트 라이트를 열거나 `argvus control-center displays night-light`를 실행하십시오. `argvus config display night-light`를 통해 색온도, 수동 활성화 및 고정 로컬 일정을 구성할 수 있습니다. 명령, 상태 및 실행 요구 사항에 대해서는 [나이트 라이트](/docs/user-guide/night-light/)를 참조하십시오.

`argvus tui-terminal --frame TITLE FOOTER COMMAND [ARG...]`는 공유된 ARGVUS 터미널 프레임 안에서 인터랙티브 명령을 실행합니다. Ctrl+E를 눌러 프레임을 닫을 수 있으며, 호출자가 현지화된 푸터를 제공합니다. 이를 터미널 안에서 사용하거나 `argvus tui-terminal --term kitty -- ...`에 전달되는 명령으로 사용하십시오. 프레임은 항상 마우스를 캡처하며 10,000줄의 기록을 유지합니다. 명령이 마우스 보고를 요청하면 프레임은 클릭, 드래그, 휠 이벤트를 명령에 전달합니다. 그 외에는 메인 화면의 명령에 대해 휠이 프레임의 기록을 스크롤하고(헤더에 뒤로 스크롤한 줄 수 ↑ N이 표시됨), 전체 화면 명령에는 화살표 키를 보냅니다. 왼쪽 버튼 드래그는 내용 영역의 텍스트를 선택하고 버튼을 놓으면 클립보드에 복사합니다. 키를 입력하거나 붙여넣으면 실시간 화면으로 돌아갑니다.

`argvus tui-terminal --term kitty --profile ai-agents`는 숨겨진 탭과 클립보드 단축키만 있는 전용 Kitty 구성을 사용합니다. 호출자가 명령과 제목을 제공하며, 창 배치는 `argvus-ai` 클래스에 대한 Hyprland 규칙에 의해 처리됩니다.

## 실행기 및 검색

`argvus control-center launcher` · `argvus launcher`

`argvus config get /launcher --effective`

검색 설정: 즐겨찾기, 최근 파일 표시, 파일 이름 색인, 색인 폴더, 제외 폴더, 색인 일시 중지, 숨김 파일 포함, 애니메이션 줄이기.

`argvus launcher-engine serve`: JSON Lines. `argvus control-center --search-catalog`: JSON. `argvus control-center --search-id ID`. `argvus projects list --resolved`.

앱 실행기에서 열기: **ARGVUS Theme Selector** · **ARGVUS Layout Mode**.

**ARGVUS Layout Mode** (`argvus layout-mode-menu`) (SUPER + Shift + M). 레이아웃 모드, 창 배치 및 작업 표시줄 위치를 선택하세요. **Tab**: Sticky / Spaced ⇄ Tile / Floating · Top / Bottom. **↑ / ↓ / ← / →**: 선택. **Enter**: 적용. **Esc**: 닫기. 레이아웃을 적용해도 현재 배경화면이 유지됩니다.

테마 및 모드 선택기는 세션 시작 화면 없이 자체 창에 진행 상황을 표시합니다. 다시 불러오기 전에 작업 표시줄의 최종 위치를 준비하고 필요한 재시작을 하나의 systemd 트랜잭션으로 묶습니다.

`argvus-lifecycle` · `SUPER + Esc`

`argvus lock` · Hyprlock

ARGVUS Lifecycle은 창의 실제 모서리 반경과 Hyprland의 전역 흐림 설정을 따릅니다. 애니메이션이 켜져 있으면 항상 페이드를 사용합니다.

Lifecycle이 열려 있는 동안 모든 모니터에서 바탕 화면 클릭과 스크롤을 차단하고 일반 Hyprland 단축키를 일시 중지합니다.

## ARGVUS Keybindings

`argvus keybindings` · `SUPER + Shift + ?`

`↑ / ↓` 이동 · `Tab` 패널 전환 · `/` 찾다 · `Esc` 닫기

패널 모서리는 제어 센터 또는 모드 선택기의 모서리 둥글기 설정을 따릅니다.

**ARGVUS 클립보드** · `argvus clipboard` · `Super + H` · `↑` `↓` (이동) · `/` (검색) · `Enter` (복사) · `Delete` (기록 지우기) · `Esc` (닫기)

**ARGVUS 클립보드 (TUI)** · `argvus clipboard --tui` · `↑` `↓` (이동) · 입력 (검색) · `Enter` (복사) · `Ctrl+D` (기록 지우기) · `Esc` (닫기)

**ARGVUS 잠금 대기 시간** · `argvus idle-timeout` · `Super + Shift + L` · `↑` `↓` (이동) · `Enter` (선택) · `Esc` (닫기)

**ARGVUS 날씨** · `argvus weather` · `Super + Shift + W` · 현재 · 앞으로 24시간 · 7일

- `argvus weather --gui` · 시간별 / 일별 · Tab 탭 · ←/→ 이동 · R 새로고침 · L 위치 · U 온도 단위 · Esc 닫기
- `argvus weather --tui` · 현재 / 앞으로 24시간 / 7일 · `Tab` / `← →` 탭 · `↑ ↓` 스크롤 · `R` 새로고침 · `L` 위치 · `Esc` 닫기

위치 · `argvus weather-location`

**작업** → **온도 단위** · `Enter` · °C ↔ °F

## ARGVUS 비밀번호 생성기

**ARGVUS 비밀번호 생성기** · `argvus password-generator` · `Super + Shift + P` · 발사통 → **ARGVUS Password Generator**

Control Center → 모양 → 신청 스타일 → 애플리케이션 인터페이스 → ARGVUS Password Generator · TUI (기본값) / GTK

- **무작위** · 8–100 문자 수 · 숫자 · 기호
- **단어** · 3–20 부분 수 · 대문자로 시작 · 전체 단어 사용
- **PIN** · 3–12

`↑` `↓` / `Tab` 이동 · `←` `→` 비밀번호 유형 선택 / 문자 수 / 부분 수 · `Enter` / `Space` 비녀장

`C` **비밀번호 복사** · `R` **비밀번호 다시 생성** · `Esc` 닫기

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

Enter를 누르면 에이전트가 별도 창에서 열리고 선택기가 닫힙니다.

### ARGVUS Calculator (TUI)

```sh
argvus calculator --tui
argvus calculator --gui
```

- `F2` · ⚙
- `F3` · 기록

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

방향키로 선택을 옮기고, `/` 또는 입력으로 검색하며, `Enter`로 선택하고, `Tab`으로 검색과 그리드를 전환합니다. `Esc`는 검색을 지우고, 이전으로 돌아간 뒤, 닫습니다.

### ARGVUS TUI

ARGVUS TUI 앱은 탭이 없는 플로팅 창으로 화면 가운데에 열립니다. 투명도와 흐림 효과를 켜면 런처 배경이 흐려집니다.

**ARGVUS Emoji (TUI)** · 110 × 28 셀

`Enter` 삽입 · `Ctrl+C` 복사

카테고리, 이모지, 즐겨찾기 별 또는 버튼을 클릭할 수 있습니다. 마우스 휠로 목록을 스크롤합니다.

## ARGVUS Capture

```text
argvus capture
argvus capture image [region|window|monitor|all] [--delay SECONDS] [--cursor] [--copy|--save|--annotate]
argvus capture video [toggle|stop|status] [region|window|monitor]
argvus capture text [region|window|monitor] [--lang LANGUAGE] [--stdout]
argvus capture history [--gui|--tui]
argvus capture video status --taskbar --follow
```

`argvus capture`는 오버레이를 엽니다. `region`은 해당 모드로 오버레이를 엽니다. `window`, `monitor`, `all`은 바로 실행됩니다. `image`는 이미지를 캡처하고, `video toggle`은 녹화를 시작하거나 일시 정지하며, `text`는 텍스트를 읽습니다. `video stop`은 녹화를 멈추고 저장합니다. `video status`는 상태를 한 줄로 출력하고, `video status --taskbar --follow`는 작업 표시줄용 상태를 스트리밍합니다. `history`는 `--gui`나 `--tui`를 지정하지 않으면 모양에서 고른 인터페이스로 기록을 엽니다.

`--delay`는 `0`, `3`, `5`, `10`초를 받습니다. `argvus capture --help`는 사용법을 출력합니다. 키, 설정, 파일은 [ARGVUS Capture](/docs/components/argvus-capture/)에 설명되어 있습니다.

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

모델 코드를 `--lang`에 지정하면 한 번의 캡처에만 적용됩니다. 저장된 설정은 유지됩니다.

`tesseract` · `tesseract-data-eng` · `tesseract-data-por` · `grim`

`--active-window`나 `--region` 없이 `argvus ocr`을 실행하면 ARGVUS Capture에서 영역을 고릅니다. 영역은 ARGVUS Capture의 텍스트 모드에서 선택합니다. `slurp`는 사용하지 않습니다.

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

## 받아쓰기 · whisper.cpp


```text
argvus dictation language pt
argvus dictation toggle
argvus dictation stop
argvus dictation cancel
argvus dictation status
```

`auto` · `en` · `pt`

`argvus dictation model import FILE`

**음성 인식** · GTK / TUI. 응용 프로그램 인터페이스에서 변환 결과 표시 방식을 선택합니다. 녹음 표시기는 GTK를 사용합니다.

- GTK · `Enter` 중지 · `Esc` 취소
- GTK / TUI · `Enter` 복사 · `Esc` 닫기
  > 변환된 텍스트를 복사하지 않았습니다. 창을 닫으시겠습니까?

마이크가 음소거되어 있습니다. 받아쓰기를 사용하려면 음소거를 해제하세요.

### 보조 도구 · `argvus-assistive-tools`

- 화면 읽기 프로그램 (Orca) · `Super+Ctrl+S` · `argvus screen-reader toggle`
- 음성 인식 (Whisper) · `Super+Ctrl+D` · `argvus dictation toggle`

Orca가 실행 중이면 ARGVUS 인터페이스 언어가 바뀔 때 자동으로 다시 시작됩니다.
