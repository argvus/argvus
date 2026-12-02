# ARGVUS Web Apps

런처에서 Web Apps를 열거나 아래 명령을 사용하세요. 이름과 HTTP 또는 HTTPS URL을 입력해 저장합니다. 저장된 앱을 검색하고 실행하거나 편집 및 삭제할 수 있습니다.

다음 명령으로 제어 센터를 열어 Web Apps에 GTK 또는 TUI를 선택할 수 있습니다.

```sh
argvus control-center appearance web-apps
argvus web-apps --gtk
argvus web-apps --tui
argvus web-apps list
argvus web-apps create --name Example --url https://example.org
argvus web-apps edit <id> --profile isolated
argvus web-apps launch <id>
argvus web-apps remove <id> --yes
```

자동 선택은 호환되는 기본 브라우저를 우선 사용하고, 필요하면 설치된 다른 브라우저를 찾습니다. 사이트, 파일, 이미지 URL 또는 테마에서 아이콘을 선택할 수 있습니다. 공유 프로필은 기존 세션을 사용하며 분리 프로필은 쿠키와 설정을 구분합니다. 프로필 데이터를 삭제하려면 별도 확인이 필요합니다.

[English reference](../../../en/components/argvus-web-apps/index.md)
