---
title: 그래픽 및 가상 머신
description: Hyprland 세션에서 렌더링 실패를 진단합니다.
---

먼저 실패한 세션의 터미널에서 다음 진단 명령을 실행하십시오:

```sh
systemd-detect-virt --vm
argvus virtualization environment
eglinfo -B
```

- `systemd-detect-virt --vm`은 하이퍼바이저를 표시하며, 물리 하드웨어에서는 `none`입니다.
- `argvus virtualization environment`는 세션이 내보내는 변수를 표시합니다: `ARGVUS_VIRTUALIZATION`, `ARGVUS_VM_RENDERER`, `AQ_NO_MODIFIERS`. 소프트웨어 렌더링이면 `LIBGL_ALWAYS_SOFTWARE`와 `ARGVUS_LOW_POWER`도 표시합니다.
- `eglinfo -B`는 렌더러를 표시합니다. GPU 이름이면 하드웨어 렌더링, `llvmpipe`이면 소프트웨어 렌더링입니다.

## 가상 머신의 소프트웨어 렌더링

`ARGVUS_VM_RENDERER=software`는 가상 머신에 사용 가능한 3D 가속이 없다는 뜻입니다. 하이퍼바이저 설정에서 3D 가속을 활성화한 뒤 가상 머신을 재시작하십시오. 그다음 `eglinfo -B`를 다시 실행하십시오.

## 화면 녹화

`gpu-screen-recorder`는 소프트웨어 렌더링(llvmpipe)에서 작동하지 않습니다. 이때 ARGVUS는 메시지를 표시합니다. 화면을 녹화하려면 가상 머신에서 3D 가속을 활성화하십시오.

## 렌더러 강제 지정

직접 렌더러를 선택하려면 `/etc/environment`에 `ARGVUS_VM_RENDERING`을 `software` 또는 `hardware`로 설정한 뒤 재부팅하십시오. 기본값인 `auto`로 되돌리면 자동 감지를 사용합니다. 해결책으로 `user.lua`에 `LIBGL_ALWAYS_SOFTWARE`를 설정하지 마십시오. 이후에 시작되는 프로그램에만 영향을 주며, 컴포지터에는 영향을 주지 않습니다. 자세한 내용은 [가상 머신](/docs/user-guide/virtual-machines/)을 참조하십시오.

그래픽 스택이 필요로 하는지 확인하지 않고 물리 하드웨어에서 소프트웨어 렌더링을 강제하지 마십시오.
