---
title: 가상 머신
description: 가상 그래픽 하드웨어로 ARGVUS를 실행하십시오.
---

ARGVUS는 `systemd-detect-virt --vm`으로 가상 머신을 감지합니다. 이 도구가 답하지 못하면 펌웨어 이름(DMI 데이터)을 읽습니다. 감지는 그래픽 드라이버에 의존하지 않습니다.

로그인 화면과 세션은 모두 `argvus virtualization environment`를 호출하므로, 같은 방식으로 화면을 그립니다.

## 렌더러

ARGVUS는 모든 가상 머신에서 소프트웨어 렌더링을 강제하지 않습니다. `eglinfo`로 Mesa에게 실제 렌더러를 묻습니다:

- 가상 머신에서 3D 가속이 활성화된 경우(예: QEMU/KVM의 `virtio-vga-gl`, VMware 또는 VirtualBox의 3D 가속), 세션은 하드웨어 렌더러를 사용합니다.
- 3D 가속이 없으면 세션은 소프트웨어 렌더링을 사용합니다. `LIBGL_ALWAYS_SOFTWARE=1`과 `ARGVUS_LOW_POWER=1`을 내보내며, 이는 데스크톱이 수행하는 작업을 줄입니다.

모든 가상 머신 세션은 다음 변수도 내보냅니다:

| 변수 | 값 |
| --- | --- |
| `ARGVUS_VIRTUALIZATION` | 하이퍼바이저(예: `kvm`, `oracle`). 물리 하드웨어에서는 `none`. |
| `ARGVUS_VM_RENDERER` | `hardware` 또는 `software`. |
| `AQ_NO_MODIFIERS` | `1`. 가상 GPU는 버퍼 수정자를 알리지만, 이후 스캔아웃이 이를 거부합니다. |

가상 머신에서도 시각 효과는 계속 활성화되어 있습니다.

`gpu-screen-recorder`를 사용한 화면 녹화는 소프트웨어 렌더링(llvmpipe)에서는 작동하지 않습니다. 이 경우 ARGVUS는 명확한 메시지를 표시합니다. 가상 머신에서 3D 가속을 활성화하면 녹화가 작동합니다.

## 재정의

시스템 환경(예: `/etc/environment`)에 `ARGVUS_VM_RENDERING`을 설정하십시오:

```sh
ARGVUS_VM_RENDERING=software
```

값은 `auto`(기본값), `software`, `hardware`입니다. 로그인 화면도 시스템 환경을 읽으므로, 변경 후 머신을 재부팅하십시오.

`user.lua`에서 `LIBGL_ALWAYS_SOFTWARE`를 설정하는 것은 더 이상 권장되는 대체 방법이 아닙니다. 이후에 시작되는 프로그램에만 영향을 주며, 컴포지터에는 영향을 주지 않습니다. 대신 `ARGVUS_VM_RENDERING`을 사용하십시오.

## 테스트된 구성

QEMU/KVM은 3D 가속을 켠 경우와 끈 경우 모두 테스트했습니다. VirtualBox, VMware, Hyper-V는 이 버전에서 테스트하지 않았으므로 동작이 검증되지 않았습니다.

## 게스트 통합

다음 게스트 패키지는 선택 사항입니다:

- VirtualBox용 `virtualbox-guest-utils`. 설치되어 있으면 세션이 VirtualBox 게스트 클라이언트를 자동으로 시작합니다.
- QEMU/KVM용 `qemu-guest-agent`.
- VMware용 `open-vm-tools`.
- Hyper-V용 `hyperv`.

어떤 가상 머신에서도 클립보드 공유를 보장하지 않습니다.

## 진단

```sh
systemd-detect-virt --vm
argvus virtualization environment
eglinfo -B
```

`systemd-detect-virt --vm`은 하이퍼바이저 또는 `none`을 표시합니다. `argvus virtualization environment`는 세션 변수를 표시합니다. `eglinfo -B`는 사용 중인 렌더러를 표시합니다. GPU 이름이면 하드웨어 렌더링, `llvmpipe`이면 소프트웨어 렌더링입니다.

가상 머신이 여전히 렌더링하지 못하면 [그래픽 문제 해결](/docs/user-guide/troubleshooting/graphics-and-virtual-machines/)을 참조하십시오.
