---
title: ARGVUS 디스크 사용량 분석기
description: 테마가 적용된 Kitty 창에서 ncdu를 사용하여 디스크 사용량을 인터랙티브하게 탐색하세요.
---
애플리케이션 실행기에서 **ARGVUS 디스크 사용량 분석기**를 열거나 다음 명령어를 실행하세요:

```sh
argvus du
```
분석기는 전용의 중앙에 배치된 Kitty 창을 열고 실제 ncdu 인터페이스를 ARGVUS 프레임 안에 삽입합니다. `$HOME`에서 시작합니다. 디렉토리 경로를 편집하거나 **탐색**을 선택하여 구성된 파일 관리자를 엽니다. Superfile에서는 디렉토리로 이동한 후 **스페이스**를 눌러 선택할 수 있으며; `q` 또는 `Esc`를 눌러 취소할 수 있습니다. 다른 구성된 파일 관리자들은 정상적으로 열리지만, 선택된 디렉토리를 반환하지 않을 수 있으므로 분석기에 경로를 입력하거나 붙여넣으세요.

디렉토리, 옵션 및 작업 사이를 이동하려면 Tab 키 또는 화살표 키를 사용하세요. 그래프, 백분율, 다크 색상 테마 및 디렉토리 우선 정렬은 기본적으로 활성화되어 있습니다. 나머지 스캔 및 표시 옵션은 **Analyze**를 선택하기 전에 전환할 수 있습니다. 결과에서 ncdu의 키보드 컨트롤을 사용하세요; `q`는 폼으로 돌아가고 `Esc`는 스캔을 중지합니다. 선택한 파일이나 디렉토리를 삭제하려면 `d`를 누르세요. ncdu가 확인을 요청하며, 삭제는 영구적이고 현재 사용자의 권한을 사용합니다. 권한 상승은 요청되지 않습니다.

외부 인터페이스는 활성 ARGVUS 테마와 로케일을 따릅니다. Kitty와 ncdu가 필요하며, `argvus-devtools` 패키지가 ncdu를 제공합니다. Kitty 또는 ncdu가 없으면, 애플리케이션은 누락된 종속성을 보고합니다.

The form uses one outlined panel with Browse beside the path, six checkbox options, and Analyze at the bottom. Results appear in a separate section with the same ncdu view. Tab and Shift+Tab cycle through the path, Browse, options, and Analyze; the focused control is visibly highlighted.
