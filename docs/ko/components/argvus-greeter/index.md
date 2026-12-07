---
title: 인사 담당자
description: 로그인 인사 프로그램인 greetd가 시작되며, argvus 패키지에 포함되어 배포됩니다.
---
`argvus-greeter`은 greetd의 로그인 그리터입니다. 이는 키보드 중심의 터미널 프런트엔드로, 설치된 Wayland 세션을 탐색하고, 계정과 계정의 아바타를 표시하며, 선택한 계정에 대해 활성 ARGVUS 테마를 적용합니다.

이는 데스크탑의 단일 패키지인 `argvus` 패키지의 일부입니다. 소스는 `crates/argvus-greeter`에 있으며 `argvus` 저장소의 루트 Cargo 워크스페이스의 일원으로, `argvus`의 나머지와 함께 빌드됩니다.

그리터 자체는 사용자를 인증하지 않습니다. greetd가 PAM을 통해 인증을 처리합니다. 런처는 `argvus tui-terminal`로 그리터를 열므로, 그리터는 별도의 터미널 프로그램이 필요하지 않습니다.

그리터 구성 파일은 `/etc/argvus` 아래에 설치됩니다. 패키지가 제공하는 설정 옵션을 보려면 `argvus greeter-setup --help`을 사용하십시오. `--enable`과 `--now`는 `/etc/greetd/config.toml`을 다시 설치하지만, 기존 `[initial_session]` 섹션(**System Administration > Users & Groups > Users**에서 설정한 자동 로그인)은 유지하고 `Kept automatic login from the previous greetd config`를 출력합니다. 로그인 흐름에 대해서는 [Sessions](/docs/user-guide/sessions/)를 참조하십시오.

로그인 핸드오프 소켓은 각 클라이언트를 커널 피어 자격으로 인증합니다. root, 헬퍼 소유자 및 greetd에 의해 인증된 계정만 제어 명령을 보낼 수 있습니다. 소켓이 사용자 간 연결을 허용하더라도 다른 로컬 계정은 거부됩니다. 준비된 DRM 프레임은 원래 디스크립터에 연결되어 있으며, 헬퍼는 디스플레이를 인수하기 전에 해당 디스크립터를 기다립니다.

인증 필드에 포커스가 있을 때, 인쇄 가능한 문자(`j` 및 `k` 포함)가 응답에 입력됩니다. Tab과 Shift-Tab은 포커스를 이동시키고, Backspace는 마지막 문자를 제거합니다. 이는 비밀 및 비비밀 프롬프트에 적용됩니다.

계정 목록은 선택한 계정이 표시되도록 스크롤되며, 터미널을 탐색하거나 크기를 조정할 때 이를 유지합니다.
