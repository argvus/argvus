---
title: 인사 담당자
description: 로그인 인사 프로그램인 greetd가 시작되며, argvus 패키지에 포함되어 배포됩니다.
---
`argvus-greeter`은 greetd의 로그인 그리터입니다. 이는 키보드 중심의 터미널 프런트엔드로, 설치된 Wayland 세션을 탐색하고, 계정과 계정의 아바타를 표시하며, 선택한 계정에 대해 활성 ARGVUS 테마를 적용합니다.

이는 데스크탑의 단일 패키지인 `argvus` 패키지의 일부입니다. 소스는 `crates/argvus-greeter`에 있으며 `argvus` 저장소의 루트 Cargo 워크스페이스의 일원으로, `argvus`의 나머지와 함께 빌드됩니다.

그리터 자체는 사용자를 인증하지 않습니다. greetd가 PAM을 통해 인증을 처리합니다. 런처는 `argvus tui-terminal`로 그리터를 열므로, 그리터는 별도의 터미널 프로그램이 필요하지 않습니다.

그리터 구성 파일은 `/etc/argvus` 아래에 설치됩니다. 패키지가 제공하는 설정 옵션을 보려면 `argvus greeter-setup --help`을 사용하십시오. `--enable`과 `--now`는 `/etc/greetd/config.toml`을 다시 설치하지만, 기존 `[initial_session]` 섹션(**System Administration > Users & Groups > Users**에서 설정한 자동 로그인)은 유지하고 `Kept automatic login from the previous greetd config`를 출력합니다. 로그인 흐름에 대해서는 [Sessions](/docs/user-guide/sessions/)를 참조하십시오.

세션은 `/usr/share/wayland-sessions`와 `/usr/share/xsessions`에서 검색됩니다. X11 세션은 `startx`(패키지 `xorg-xinit`)와 `Xorg`(패키지 `xorg-server`)가 모두 설치된 경우에만 나타나며, `startx`를 통해 시작됩니다. 읽을 수 없는 세션 디렉터리와 항목은 건너뛰고 기록되므로, 잘못된 `.desktop` 파일 하나가 다른 세션을 숨기지 않습니다. `XDG_CURRENT_DESKTOP`에는 세션의 모든 `DesktopNames`가 `:`로 이어져 전달되고, `XDG_SESSION_DESKTOP`에는 첫 번째 값이 전달됩니다.

`greeter.toml`의 `[session]` 섹션에 있는 `default` 값은 정확히 하나의 세션을 선택합니다. 먼저 ID(`.desktop` 파일 이름), 다음으로 이름, 그다음으로 `DesktopNames` 순서로 일치하는 항목을 찾습니다. 예를 들어 `default = "hyprland"`은 ARGVUS가 아니라 일반 Hyprland를 선택합니다. `default`가 `argvus`이고 ARGVUS 세션이 설치되어 있지 않으면 다른 Hyprland 세션이 선택됩니다.

잘못되었거나 읽을 수 없는 `greeter.toml`이 있어도 로그인은 막히지 않습니다. 그리터는 기본값으로 실행되고 상태 줄에 경고를 표시합니다. 번역 카탈로그가 없으면 내장된 영어 텍스트를 사용합니다. 로그인 화면이 예기치 않게 닫히면 다시 열립니다. 연속으로 다섯 번 실패하면 그리터 컴포지터가 종료되고 greetd가 그리터를 다시 시작합니다. 최소 60초 동안 실행된 로그인 화면은 실패 횟수를 새로 셉니다.

로그인 핸드오프 소켓은 각 클라이언트를 커널 피어 자격으로 인증합니다. root, 헬퍼 소유자 및 greetd에 의해 인증된 계정만 제어 명령을 보낼 수 있습니다. 소켓이 사용자 간 연결을 허용하더라도 다른 로컬 계정은 거부됩니다. 준비된 DRM 프레임은 마스터를 얻는 디스크립터와 공유되며, 헬퍼는 디스플레이를 인수하기 전에 해당 디스크립터를 기다립니다. 스피너는 활성 모니터 전체에 표시됩니다.

인증 필드에 포커스가 있을 때, 인쇄 가능한 문자(`j` 및 `k` 포함)가 응답에 입력됩니다. Tab과 Shift-Tab은 포커스를 이동시키고, Backspace는 마지막 문자를 제거합니다. 이는 비밀 및 비비밀 프롬프트에 적용됩니다.

Esc는 입력한 텍스트를 지웁니다. 입력된 내용이 없으면 Esc는 진행 중인 로그인 시도를 취소합니다. PAM이 작업 중이어도 취소되며, 포커스는 계정 목록으로 이동합니다. 세션이 이미 시작된 뒤에는 시도를 취소할 수 없습니다. 시도가 열려 있는 동안 다른 계정이나 다른 세션을 선택하면 해당 시도가 취소되므로, 비밀번호가 이전에 선택한 계정으로 전송되지 않습니다.

Ctrl+U는 인증 필드를 지웁니다. 그 밖의 Ctrl, Alt, Super 조합은 문자를 입력하지 않습니다. 잠긴 계정이나 잠금 해제까지 남은 시간 같은 PAM 메시지는 시도 결과와 함께 계속 표시되며, 흔한 PAM 오류(계정 잠김 또는 만료, 비밀번호 만료, 시도 횟수 초과, 로그인 허용 안 됨)는 번역됩니다.

시작할 때 로그인 화면은 시스템에 설정된 키보드를 컴포지터에 적용합니다. 키보드 설정은 먼저 `/etc/vconsole.conf`의 `XKB*` 값에서, 그다음 `/etc/X11/xorg.conf.d/00-keyboard.conf`에서, 마지막으로 `/etc/vconsole.conf`의 `KEYMAP`을 `/usr/share/systemd/kbd-model-map`으로 변환한 값에서 가져옵니다. 이 작업은 `/etc/argvus/hyprland-argvus-greeter.lua`에 변형(variant) 없이 `kb_layout = "us"`가 아직 남아 있을 때만 수행됩니다. 그곳에 설정된 다른 레이아웃이나 변형은 그대로 유지됩니다. 시스템에 설정된 것이 없거나 적용에 실패하면 레이아웃은 그대로 남고 로그인은 계속됩니다. 로그인 키보드를 바꾸려면 예를 들어 `localectl set-x11-keymap br abnt2`를 실행하세요. 새 설정은 로그인 화면이 다음에 시작될 때 적용됩니다.

비밀번호 입력란의 오른쪽 아래 모서리에 키보드 아이콘과 활성 레이아웃 이름이 표시됩니다(예: `Portuguese (Brazil)`). Caps Lock이 켜져 있으면 "Caps Lock 켜짐" 경고가 아이콘 옆의 레이아웃 이름 대신 표시됩니다. 표시는 약 0.5초 안에 갱신됩니다. 컴포지터가 키보드를 보고하지 않으면 아무것도 표시되지 않습니다.

계정 목록은 선택한 계정이 표시되도록 스크롤되며, 터미널을 탐색하거나 크기를 조정할 때 이를 유지합니다.
