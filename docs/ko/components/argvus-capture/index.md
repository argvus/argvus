---
title: ARGVUS Capture
description: 스크린샷, 화면 녹화, 텍스트와 QR 코드 읽기, 고정한 이미지, 캡처 기록을 키보드나 마우스로 사용합니다.
---

ARGVUS Capture는 화면 이미지를 찍고 화면을 녹화합니다. 또한 이미지에서 텍스트와 QR 코드를 읽습니다. 이전 `hyprshot` 스크립트를 대체합니다. 영역, 창, 모니터 또는 모든 모니터에서 동작합니다.

**Print** 키로 열거나 다음 명령을 실행합니다.

```sh
argvus capture                 # 이미지 모드로 오버레이 열기
argvus capture image window    # 지금 포커스된 창 캡처
argvus capture video toggle    # 포커스된 모니터의 녹화 시작 또는 일시 정지
argvus capture text region     # 영역을 선택하고 텍스트 읽기
argvus capture history --gui   # 기록을 창으로 열기
```

오버레이는 화면 전체를 덮습니다. 모드와 범위를 고른 뒤 **Enter**를 누르거나 선택 영역을 두 번 클릭합니다.

## 명령

```text
argvus capture
argvus capture image [region|window|monitor|all] [--delay SECONDS] [--cursor] [--copy|--save|--annotate]
argvus capture video [toggle|stop|status] [region|window|monitor]
argvus capture text [region|window|monitor] [--lang LANGUAGE] [--stdout]
argvus capture history [--gui|--tui]
```

- 범위가 없는 `image`, 또는 `region`을 쓴 `image`는 오버레이를 엽니다. `window`, `monitor`, `all`을 쓰면 바로 캡처합니다.
- `--delay`는 `0`, `3`, `5`, `10`초를 받습니다. 먼저 카운트다운을 보여 줍니다.
- `--cursor`는 포인터를 이미지에 포함합니다.
- `--copy`, `--save`, `--annotate`는 이번 캡처에만 쓸 동작을 고릅니다. 이 옵션이 없으면 바로 캡처하는 경우(`window`, `monitor`, `all`)에는 저장하고 복사합니다. 오버레이의 영역은 환경설정에서 정한 동작을 사용합니다.
- 범위 없이 `video toggle`을 쓰면 포커스된 모니터를 녹화합니다. `video region`은 오버레이를 동영상 모드로 엽니다. `video window`는 포커스된 창을 녹화합니다. `all`은 녹화에 사용할 수 없습니다.
- `video stop`은 녹화를 멈추고 파일을 저장합니다.
- `video status`는 상태를 한 줄로 출력합니다. `video status --taskbar --follow`는 상태가 바뀔 때마다 JSON 한 줄을 출력합니다. 작업 표시줄이 이 형식을 사용합니다.
- `text`는 선택한 영역의 텍스트를 읽습니다. `--lang`은 `por` 같은 언어 코드를 받습니다. `--stdout`은 화면에 보여 주는 대신 텍스트를 출력합니다.
- `history`는 캡처 목록을 보여 줍니다. 화면 형태는 모양 설정을 따릅니다. 아래 기록 항목을 보세요.

`argvus capture --help`는 사용법을 출력합니다.

## 키보드 단축키

기본 단축키는 [키보드 단축키](/docs/argvus-hyprland/keyboard-shortcuts/)에 나와 있습니다.

| 단축키 | 동작 |
| --- | --- |
| `Print` | ARGVUS Capture 열기 |
| `SUPER + Print` | 포커스된 창 캡처(클릭 필요 없음) |
| `SUPER + Shift + Print` | 포커스된 모니터 캡처 |
| `SUPER + Ctrl + Print` | 텍스트 읽기(`argvus ocr`, 「텍스트와 QR 코드」 항목 참고) |
| `SUPER + G` | 화면 녹화 시작, 일시 정지 또는 재개 |
| `SUPER + Shift + G` | 녹화를 멈추고 저장 |

## 오버레이의 키

각 키는 표시된 모드에서 동작합니다. 모드에 나열되지 않은 키는 그 모드에서 아무 일도 하지 않습니다.

| 키 | 동작 | 모드 |
| --- | --- | --- |
| `1` | 이미지 모드 | 모두 |
| `2` | 동영상 모드 | 모두 |
| `3` | 텍스트 모드 | 모두 |
| `R` | 영역 | 모두 |
| `W` | 창 | 모두 |
| `M` | 모니터 | 모두 |
| `A` | 모든 모니터 | 이미지 |
| `D` | 지연: 0, 3, 5, 10초를 순서대로 바꿈 | 모두 |
| `K` | 포인터 포함 | 이미지 |
| `O` | 녹화에 시스템 소리 포함 | 동영상 |
| `N` | 녹화에 마이크 포함 | 동영상 |
| `L` | 텍스트 언어 | 텍스트 |
| `C` | 이미지 복사 | 이미지 |
| `S` | 이미지 저장 및 복사 | 이미지 |
| `E` | 주석 달기 | 이미지 |
| `T` | 텍스트 추출 | 이미지 |
| `Q` | QR 코드 읽기 | 이미지, 텍스트 |
| `P` | 이미지를 화면에 고정 | 이미지 |
| `H` | 기록 열기 | 모두 |
| `?` 또는 `F1` | 도움말 표시 | 모두 |
| `Esc` | 뒤로 가기 | 모두 |
| `Enter` | 모드의 기본 동작 실행 | 모두 |
| 화살표 | 십자선, 선택 영역 또는 대상 이동 | 모두 |
| `Ctrl` + 화살표 | 1픽셀 이동 | 모두 |
| `Shift` + 화살표 | 선택 영역 크기 조정 | 모두 |
| `Space` | 첫 번째 모서리를 정한 다음 두 번째 모서리 정하기 | 모두 |
| `Tab` | 다음 창, 모니터 또는 컨트롤 | 모두 |

글자 키는 대문자와 소문자 모두 동작합니다. **영역을 선택한 후**가 **동작 키 기다리기**로 설정되어 있으면, 영역을 고른 뒤 동작 키(`C`, `S`, `E`, `T`, `Q`, `P`) 중 하나를 누릅니다. 텍스트 모드에서 `Enter`는 텍스트를 읽습니다. 동영상 모드에서 `Enter`는 녹화를 시작합니다.

## 마우스

마우스는 키보드와 같은 일을 합니다.

- 포인터를 움직이면 창이나 모니터가 강조됩니다.
- 드래그하면 영역을 선택합니다. 선택 영역 안을 드래그하면 옮기고, 가장자리를 드래그하면 크기를 바꿉니다.
- 두 번 클릭하면 강조된 영역을 확정합니다.
- 오른쪽 클릭하면 뒤로 갑니다.

## 이미지

- **복사**는 이미지를 클립보드에 넣습니다.
- **저장 및 복사**는 PNG 파일을 저장하고 복사합니다. 파일을 저장할 수 없으면 이미지는 클립보드에만 남고, 메시지로 알려 줍니다.
- **주석 달기**는 이미지를 저장하고 주석 편집기(`satty`)에서 엽니다. 원본 파일은 바뀌지 않습니다. 주석이 달린 사본은 옆에 저장되며, 이름에 `- annotated`가 붙습니다.
- **텍스트 추출**과 **QR 코드 읽기**는 아래에서 설명합니다.
- **고정**은 이미지를 저장하고 다른 창 위의 작은 창에 보여 줍니다. 「고정」 항목을 보세요.
- **지연**은 캡처 전에 카운트다운과 함께 기다립니다. 카운트다운 중에 ARGVUS Capture를 다시 시작하면 취소됩니다. 카운트다운을 클릭해도 취소됩니다.

저장된 이미지마다 알림이 뜹니다. 알림에는 **열기**, **폴더 열기**, **주석 달기**가 있습니다.

## 녹화

- `2`를 누르면 동영상 모드가 됩니다. 영역을 고르고 **Enter**를 누릅니다. 얇은 테두리가 녹화되는 영역을 표시합니다.
- **SUPER + G**는 포커스된 모니터를 녹화합니다. 다시 누르면 일시 정지하고, 한 번 더 누르면 재개합니다.
- **SUPER + Shift + G**는 녹화를 멈추고 파일을 저장합니다. **열기**와 **폴더 열기**가 있는 알림이 뜹니다.
- 녹화는 `gpu-screen-recorder`로 기록합니다. 녹화를 시작한 명령이 끝나도 계속 실행됩니다.
- 시스템 소리와 마이크는 하나의 오디오 트랙으로 합쳐집니다. 오버레이의 `O`와 `N`, 또는 환경설정에서 켜거나 끕니다.

**알려진 제한:** 창 녹화는 창이 있던 위치를 기록합니다. 창을 옮겨도 따라가지 않습니다.

작업 표시줄 표시기는 녹화 상태를 보여 줍니다. 툴팁에는 마이크를 녹음하는 중인지도 나타납니다.

## 텍스트와 QR 코드

- **텍스트** 기능에는 선택 패키지 `argvus-assistive-tools`와 최소 한 개의 Tesseract 언어가 필요합니다. 없으면 오버레이에 "텍스트를 추출하려면 argvus-assistive-tools와 Tesseract 언어를 설치하세요"라고 표시됩니다.
- `--stdout`을 쓰지 않으면 `argvus ocr`이 텍스트를 보여 줍니다. `--stdout`을 쓰면 텍스트를 출력합니다.
- 텍스트 모드에서 `L`을 누르거나 `--lang`을 쓰면, 한 번의 캡처에 설치된 다른 언어를 고를 수 있습니다. 저장된 언어는 바뀌지 않습니다.
- **SUPER + Ctrl + Print**는 `argvus ocr`을 실행합니다. 영역을 고르면 ARGVUS Capture가 텍스트 모드로 열립니다. 이 단축키는 보조 도구가 설치되어 있을 때만 만들어집니다.
- **QR 코드:** `Q`는 이미지의 코드를 읽습니다. 코드는 창에 텍스트로 표시됩니다. 코드에는 어떤 주소든 들어 있을 수 있으므로 절대 열지 않습니다. 코드를 찾지 못하면 알림으로 알려 줍니다.

## 고정

고정한 이미지는 자체 클래스를 가진 일반 창입니다. Hyprland가 이 창을 떠 있게 하고 고정하므로, 일반적인 창 단축키도 이 창에서 동작합니다.

고정한 창에서는 다음과 같이 사용합니다.

| 키 | 동작 |
| --- | --- |
| 화살표 | 이미지 이동 |
| `+` 또는 `-` | 크게 또는 작게 |
| `C` | 이미지 복사 |
| `E` | 이미지에 주석 달기 |
| `Esc` 또는 `Q` | 고정한 창 닫기 |

## 기록

`argvus capture history`는 두 폴더의 이미지와 녹화를 최신순으로 보여 줍니다. 화면 형태는 제어 센터 → 모양 → 애플리케이션 스타일 → 애플리케이션 인터페이스 → **ARGVUS Capture**에서 설정합니다.

- **그래픽**은 창을 엽니다.
- **터미널**(기본값)은 터미널 창을 엽니다.

두 화면에서 키는 같습니다.

| 키 | 동작 | 적용 대상 |
| --- | --- | --- |
| `Enter` | 파일 열기 | 이미지와 녹화 |
| `F` | 파일이 있는 폴더 열기 | 이미지와 녹화 |
| `C` | 이미지 복사 | 이미지만 |
| `E` | 이미지에 주석 달기 | 이미지만 |
| `P` | 이미지를 화면에 고정 | 이미지만 |
| `Delete` | 확인 후 파일을 휴지통으로 이동 | 이미지와 녹화 |
| `Esc` | 기록 닫기 | 모두 |

`C`, `E`, `P`는 녹화에는 아무 일도 하지 않으며, 기록에 메시지가 나타납니다. **Delete**는 두 화면 모두에서 확인을 요청합니다. 창에서는 **Esc**가 먼저 확인을 취소합니다. 터미널에서는 화살표, `Page Up`, `Page Down`, `Home`, `End`로 목록을 이동합니다.

## 환경설정

환경설정은 **제어 센터 → 도구 및 진단 → Capture**에 있습니다. 또는 `argvus control-center capture`를 실행합니다. 이 페이지에는 **이미지**와 **녹화**라는 두 그룹이 있습니다. 각 변경은 바로 저장됩니다. 설정은 `/extensions/capture` 아래 구성에 저장됩니다.

| 페이지의 레이블 | 저장되는 키 | 기본값 | 선택지(저장되는 값) |
| --- | --- | --- | --- |
| 영역을 선택한 후 | `region_action` | 주석 달기 | 주석 달기(`annotate`), 저장 및 복사(`save`), 복사(`copy`), 동작 키 기다리기(`ask`) |
| 이미지에 포인터 포함 | `show_cursor` | 끔 | 켬(`true`), 끔(`false`) |
| 지연 | `delay` | 지연 없음 | 지연 없음(`0`), 3, 5, 10초(`3`, `5`, `10`) |
| 이미지 폴더 | `image_directory` | Pictures 폴더 → `Screenshots` | 절대 경로 또는 `~/...` |
| 프레임 속도 | `video_fps` | 60 | `30`, `60` |
| 파일 형식 | `video_format` | MKV | `mkv`, `mp4` |
| 시스템 소리 녹음 | `system_audio` | 켬 | `true`, `false` |
| 마이크 녹음 | `microphone` | 음소거가 아닐 때 | 음소거가 아닐 때(`auto`), 항상(`on`), 안 함(`off`) |
| 녹화 폴더 | `video_directory` | Videos 폴더 → `Screen recordings` | 절대 경로 또는 `~/...` |

- **음소거가 아닐 때**는 기본 입력 장치가 있고 음소거되지 않은 경우에 마이크를 녹음합니다. **항상**은 기본 입력 장치가 있으면 녹음합니다. **안 함**은 마이크를 녹음하지 않습니다.
- 비어 있거나 상대 경로인 폴더 설정은 무시되고 기본 폴더를 사용합니다.
- 올바르지 않은 값은 기본값으로 돌아갑니다. 다른 설정은 그대로 적용됩니다.
- 폴더 설정은 새 파일이 저장될 위치만 바꿉니다. 기존 파일은 옮기지 않습니다.

## 파일과 폴더

폴더를 고르지 않으면 파일은 XDG 사용자 폴더에 저장됩니다.

| 종류 | 폴더(영어 이름) | 파일 이름 |
| --- | --- | --- |
| 이미지 | `Pictures/Screenshots` | `Screenshot 2026-12-26_13-00-00.png` |
| 주석이 달린 이미지 | 같은 폴더 | `Screenshot 2026-12-26_13-00-00 - annotated.png` |
| 녹화 | `Videos/Screen recordings` | `Screen recording 2026-12-26_13-00-00.mkv`(또는 `.mp4`) |

- 폴더 이름은 번역에서 가져오며, 여기서는 영어로 보여 줍니다. 폴더가 없으면 만듭니다.
- 파일은 절대 덮어쓰지 않습니다. 이미 쓰는 이름이면 번호가 붙습니다(예: `Screenshot 2026-12-26_13-00-00 (2).png`).
- 파일은 완전히 저장된 뒤에만 나타납니다.
- 녹화 상태는 `$XDG_CACHE_HOME/argvus/hypr`(또는 `~/.cache/argvus/hypr`) 캐시에 보관됩니다. 작업 표시줄이 이를 읽습니다. 이 파일은 편집하지 마세요.

## hypr-screenshot과의 호환성

`argvus hypr-screenshot`은 계속 동작합니다. 이 명령은 `argvus capture`를 호출합니다.

| 이전 옵션 | 지금 |
| --- | --- |
| `--image-region` | `argvus capture image region` |
| `--image-window` | `argvus capture image window` |
| `--image-full` | `argvus capture image monitor` |
| `--video-full` | `argvus capture video toggle` |
| `--video-full-stop` | `argvus capture video stop` |
| `--video-full-status` | `argvus capture video status` |
| `status --taskbar --follow` | `argvus capture video status --taskbar --follow` |

사용자 구성에 있는 `hypr-screenshot.sh` 사본은 이 경로만 대체합니다. 기본 단축키와 작업 표시줄은 그 사본을 사용하지 않습니다. 두 곳 모두 `argvus capture`를 직접 호출합니다.

## 패키지

ARGVUS Capture는 다음 프로그램을 사용합니다.

- `grim`은 이미지를 찍습니다.
- `satty`는 주석을 편집합니다.
- `gpu-screen-recorder`는 화면을 녹화합니다.
- `wl-clipboard`(`wl-copy`)는 클립보드를 채웁니다.
- `xdg-user-dirs`는 이미지와 녹화 폴더를 제공합니다.
- `libnotify`(`notify-send`)는 알림을 보여 줍니다.
- `libpulse`(`pactl`)는 마이크를 확인합니다.

`argvus` 패키지는 `grim`, `satty`, `gpu-screen-recorder`, `xdg-user-dirs`, `libnotify`, `libpulse`에 의존합니다. `argvus-desktop` 패키지는 `wl-clipboard`에 의존합니다. `argvus-assistive-tools`는 선택 사항이며 텍스트 읽기에만 필요합니다.

## 문제 해결

- **오버레이가 열리지 않거나 layer shell 오류가 보입니다.** ARGVUS Capture에는 layer-shell을 지원하는 컴포지터가 필요합니다. Hyprland가 이를 제공합니다.
- **이미지가 찍히지 않습니다.** `grim`이 설치되어 있는지, Hyprland가 실행 중인지 확인하세요.
- **주석 달기가 아무 일도 하지 않습니다.** `satty`가 설치되어 있는지 확인하세요.
- **텍스트 읽기가 argvus-assistive-tools 설치를 요청합니다.** 선택 패키지와 Tesseract 언어를 설치하세요. 그다음 `argvus ocr languages`를 실행해 설치된 언어를 확인합니다.
- **녹화가 시작되지 않습니다.** 녹화기는 10초 안에 파일을 열어야 합니다. `gpu-screen-recorder`가 설치되어 있는지 확인하고, `argvus capture video status`를 실행해 상태를 확인하세요.
- **녹화가 저장되지 않았다고 나옵니다.** 폴더의 여유 공간을 확인하세요. 긴 녹화를 멈추는 데 최대 2분이 걸릴 수 있습니다.
- **마이크가 녹음되지 않습니다.** 환경설정의 **마이크 녹음**을 확인하세요. **음소거가 아닐 때**를 쓰는 경우 기본 입력 장치가 있고 음소거되지 않아야 합니다. 작업 표시줄 툴팁도 확인하세요.
- **고정한 이미지가 닫히지 않습니다.** 고정한 창을 클릭한 뒤 **Esc** 또는 **Q**를 누르세요.
- **설정이 적용되지 않습니다.** 값이 올바르지 않을 수 있습니다. 올바르지 않은 값은 기본값으로 돌아갑니다. 제어 센터에서 설정을 다시 지정하세요.

## 관련 문서

- [키보드 단축키](/docs/argvus-hyprland/keyboard-shortcuts/)
- [작업 표시줄](/docs/argvus-shell/taskbar/)
- [명령줄](/docs/reference/command-line/)
- [제어 센터](/docs/components/argvus-control-center/)
