---
title: 仮想マシン
description: 仮想グラフィックハードウェアでARGVUSを実行します。
---

ARGVUS は `systemd-detect-virt --vm` で仮想マシンを検出します。このツールが応答できない場合は、ファームウェアの名前 (DMI データ) を読み取ります。検出はグラフィックドライバーに依存しません。

ログイン画面とセッションはどちらも `argvus virtualization environment` を呼び出すため、同じ方法で描画します。

## レンダラー

ARGVUS は、すべての仮想マシンでソフトウェアレンダリングを強制しません。`eglinfo` を使って Mesa に実際のレンダラーを問い合わせます:

- 仮想マシンで 3D アクセラレーションが有効な場合 (例: QEMU/KVM の `virtio-vga-gl`、VMware や VirtualBox の 3D アクセラレーション)、セッションはハードウェアレンダラーを使用します。
- 3D アクセラレーションがない場合、セッションはソフトウェアレンダリングを使用します。`LIBGL_ALWAYS_SOFTWARE=1` と `ARGVUS_LOW_POWER=1` をエクスポートし、デスクトップの処理負荷を減らします。

仮想マシン内のすべてのセッションは、さらに次の変数もエクスポートします:

| 変数 | 値 |
| --- | --- |
| `ARGVUS_VIRTUALIZATION` | ハイパーバイザー名 (`kvm`、`oracle` など)。物理ハードウェアでは `none`。 |
| `ARGVUS_VM_RENDERER` | `hardware` または `software`。 |
| `AQ_NO_MODIFIERS` | `1`。仮想 GPU はバッファー修飾子を通知しますが、その後スキャンアウトがそれを拒否します。 |

仮想マシンでも視覚効果は有効のままです。

`gpu-screen-recorder` による画面録画は、ソフトウェアレンダリング (llvmpipe) では動作しません。その場合、ARGVUS は明確なメッセージを表示します。仮想マシンで 3D アクセラレーションを有効にすると録画できます。

## 上書き

システム環境 (例: `/etc/environment`) に `ARGVUS_VM_RENDERING` を設定します:

```sh
ARGVUS_VM_RENDERING=software
```

値は `auto` (既定値)、`software`、`hardware` です。ログイン画面もシステム環境を読み取るため、変更後はマシンを再起動してください。

`user.lua` で `LIBGL_ALWAYS_SOFTWARE` を設定する方法は、推奨されるフォールバックではなくなりました。この設定は後から起動したプログラムにのみ影響し、コンポジターには影響しません。代わりに `ARGVUS_VM_RENDERING` を使用してください。

## テスト済みの構成

QEMU/KVM は 3D アクセラレーションの有無の両方でテストしました。VirtualBox、VMware、Hyper-V はこのバージョンではテストしていないため、動作は検証されていません。

## ゲスト統合

次のゲストパッケージは任意です:

- `virtualbox-guest-utils` (VirtualBox 用)。インストールされていると、セッションは VirtualBox のゲストクライアントを自動的に起動します。
- `qemu-guest-agent` (QEMU/KVM 用)。
- `open-vm-tools` (VMware 用)。
- `hyperv` (Hyper-V 用)。

どの仮想マシンでも、クリップボードの共有は保証されません。

## 診断

```sh
systemd-detect-virt --vm
argvus virtualization environment
eglinfo -B
```

`systemd-detect-virt --vm` はハイパーバイザー名または `none` を表示します。`argvus virtualization environment` はセッションの変数を表示します。`eglinfo -B` は使用中のレンダラーを表示します。GPU 名であればハードウェアレンダリング、`llvmpipe` であればソフトウェアレンダリングです。

仮想マシンでまだ描画できない場合は、[グラフィックスのトラブルシューティング](/docs/user-guide/troubleshooting/graphics-and-virtual-machines/) を参照してください。
