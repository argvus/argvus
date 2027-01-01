---
title: グラフィックスと仮想マシン
description: Hyprlandセッションでのレンダリングの失敗を診断する。
---

仮想マシンでは、まず次の診断コマンドを、失敗しているセッションのターミナルで実行してください:

```sh
systemd-detect-virt --vm
argvus virtualization environment
eglinfo -B
```

- `systemd-detect-virt --vm` はハイパーバイザー名を表示します。物理ハードウェアでは `none` です。
- `argvus virtualization environment` はセッションがエクスポートする変数を表示します: `ARGVUS_VIRTUALIZATION`、`ARGVUS_VM_RENDERER`、`AQ_NO_MODIFIERS`。ソフトウェアレンダリングの場合は `LIBGL_ALWAYS_SOFTWARE` と `ARGVUS_LOW_POWER` も表示されます。
- `eglinfo -B` はレンダラーを表示します。GPU 名であればハードウェアレンダリング、`llvmpipe` であればソフトウェアレンダリングです。

## 仮想マシンでのソフトウェアレンダリング

`ARGVUS_VM_RENDERER=software` は、仮想マシンに使用可能な 3D アクセラレーションがないことを意味します。ハイパーバイザーの設定で 3D アクセラレーションを有効にし、仮想マシンを再起動してください。その後、`eglinfo -B` をもう一度実行します。

## 画面録画

`gpu-screen-recorder` はソフトウェアレンダリング (llvmpipe) では動作しません。その場合、ARGVUS はメッセージを表示します。画面を録画するには、仮想マシンで 3D アクセラレーションを有効にしてください。

## レンダラーの強制

レンダラーを自分で選ぶには、`/etc/environment` に `ARGVUS_VM_RENDERING` を `software` または `hardware` で設定し、再起動します。既定値の `auto` に戻すと、自動検出に戻ります。修正として `user.lua` に `LIBGL_ALWAYS_SOFTWARE` を設定しないでください。この設定は後から起動したプログラムにのみ影響し、コンポジターには影響しません。詳しくは [仮想マシン](/docs/user-guide/virtual-machines/) を参照してください。

グラフィックスのスタックが必要とすることを確認せずに、物理ハードウェアでソフトウェアレンダリングを強制しないでください。
