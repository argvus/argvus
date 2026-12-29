# ARGVUS Web Apps

런처에서 Web Apps를 열거나 아래 명령을 사용하세요. 이름과 HTTP 또는 HTTPS URL을 입력해 저장합니다. 저장된 앱을 검색하고 실행하거나 편집 및 삭제할 수 있습니다.

다음 명령으로 제어 센터를 열어 Web Apps에 GTK 또는 TUI를 선택할 수 있습니다.

```sh
argvus control-center appearance web-apps
argvus web-apps --gui
argvus web-apps --tui
argvus web-apps list
argvus web-apps create --name Example --url https://example.org
argvus web-apps edit <id> --profile isolated
argvus web-apps launch <id>
argvus web-apps remove <id> --yes
```

TUI에서는 창에 검색창, 웹 앱 목록, 세부 정보 패널이 있습니다. 세부 정보 패널에는 이름, URL, 브라우저, 프로필, 아이콘 원본이 표시되며, 버튼은 열기, 새로 만들기, 편집, 제거입니다. Tab과 Shift+Tab으로 목록과 버튼 사이의 포커스를 옮깁니다. Enter는 포커스된 버튼을 실행합니다. 목록에서 Enter는 선택한 웹 앱을 열고, 웹 앱이 없으면 새로 만듭니다. 위아래 키로 웹 앱을 선택하고, 마우스 휠로 목록을 스크롤합니다. 양식에서는 Tab과 위아래 키로 필드와 저장, 취소 버튼을 이동합니다. Enter는 텍스트 필드를 편집하고, 선택지가 있는 필드에서는 다음 선택지로 넘깁니다. 좌우 키는 선택지가 있는 필드를 바꿉니다. 목록에서 Ctrl+N은 새로 만들기, Ctrl+E는 편집, Ctrl+Delete는 제거입니다. 양식에서 Ctrl+S는 저장입니다. Esc는 애플리케이션을 닫거나 양식을 나갑니다. 마우스로 행, 필드, 버튼을 클릭할 수 있습니다.

자동 선택은 호환되는 기본 브라우저를 우선 사용하고, 필요하면 설치된 다른 브라우저를 찾습니다. 사이트, 파일, 이미지 URL 또는 테마에서 아이콘을 선택할 수 있습니다. 공유 프로필은 기존 세션을 사용하며 분리 프로필은 쿠키와 설정을 구분합니다. 프로필 데이터를 삭제하려면 별도 확인이 필요합니다.

[English reference](../../../en/components/argvus-web-apps/index.md)
