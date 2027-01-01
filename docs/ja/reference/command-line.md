---
title: コマンドライン
description: argvusコマンド、そのサブコマンド、キー割り当てのために保持されるフラグ、およびそれぞれが実行される場所。
---
`/usr/bin/argvus` は ARGVUS の公開エントリーポイントです。これは `argvus-cli` クレートからビルドされた 1 つの Rust プログラムです。各サブコマンドは、プログラム内で実行されるか、commands ディレクトリからヘルパー実行ファイルを実行するか、またはパッケージ化されたスクリプトを実行します。

`argvus --help` を実行すると、あなたのバージョンにインストールされた一覧が表示されます。サブコマンドは先頭の `--` を付けずに書かれます。`--` 形式は、キーバインディングやデスクトップエントリで使用される場合のみ保持されます。

## 各コマンドが実行される場所

- **In-process:** このコマンドはワークスペースのライブラリであり、`argvus` 内で実行されます。別個の実行可能ファイルは存在しません。これには `config`、`theme`、`i18n`、`keys`、`gpg`、`projects`、`ssh`、`terminal`、`system-monitor`、`network`、`bluetooth`、`focus status`、`widget-telemetry`、`tui-terminal`、`sensors`、`setup` が含まれます。
- **ヘルパー:** `/usr/lib/argvus/commands/` 内の別個の実行可能ファイル。`argvus` パッケージによってインストールされます。これらは、`control-center` (ターミナル アプリケーション)、`argvus-du` (`argvus du` とともに起動)、および GTK 4 アプリケーション `taskbar-calendar`、`removable-devices`、`focus`、および `clock` です。
- **プライベート実行可能ファイル:** 別のパッケージが `/usr/lib/argvus/commands/` にインストールする実行可能ファイル。 `argvus` のみが起動します。これらには、`session`、`start`、`tty`、`sessionctl`、`launcher`、`snippets`、`git`、 `app-profiles-yazi-keymap`、`notifications`、`displayctl`、`firewall`、`accounts`、`taskbar-actions`、および `greeter-*` エントリ ポイント。
- **スクリプト:** `/bin/sh` で実行されるパッケージ化されたシェル スクリプト。これらは、以下にリストされている Hyprland スクリプト コマンドです。

`ARGVUS_COMMANDS_DIR` は、テストおよび `DESTDIR` チェックのためにコマンド ディレクトリを変更します。そこに見つからないプライベート実行可能ファイルは `PATH` で検索されます。

## アプリケーションごとに 1 ウィンドウ

ほとんどの ARGVUS アプリケーションは 1 つのウィンドウのみを保持します。再度起動しても 2 つ目のウィンドウは開きません。ウィンドウが既に開いている場合、Hyprland がそれにフォーカスし(別のワークスペースにあればそのワークスペースに切り替えます)、新しいコマンドは何も開かずに終了します。これは次に適用されます:

- `argvus launcher`、`clipboard`、`snippets`、`calculator`、`wallpapers`, `ai-agents`、`weather --tui` で起動するターミナルピッカー;
- GTK オーバーレイ `argvus clipboard --gui` と `argvus weather --gui`。これらは独自のワークスペースを持たないレイヤーシェルのオーバーレイなので、2 回目の呼び出しは何もしません。コピーを開くことも、最初のウィンドウを閉じることもありません。`argvus weather-location` には独自のロックがあります;
- `argvus control-center` と `argvus game-snake`;
- 独立パッケージ `argvus-connect`、`argvus-todo`、`argvus-backup`、`argvus-wellness`。それぞれのリポジトリで同じ規則を使います。

`argvus viewer` はこの一覧に含まれません。呼び出すたびに新しいプロセスを起動し、新しいウィンドウを開きます。`argvus files` も同様に、呼び出すたびに新しいウィンドウを開きます。

Hyprland の外ではウィンドウを見つけられないため、`$XDG_RUNTIME_DIR` にあるロックファイル `argvus-<name>.lock`(未設定の場合は `/tmp`)が判断します。

例外: `argvus ferret` は複数のウィンドウを開けます。`argvus terminal`、`argvus spf`、`argvus yazi` は 1 ウィンドウに制限されません。

## サブコマンド

|コマンド |走る |メモ |
| --- | --- | --- |
| `argvus config ...` | 処理中 | 構成モデルとツール。`theme-switch`および`effects-toggle`からもアクセスされます。 |
| `argvus theme ...` | 処理中 | `apply ID`はテーマスイッチです（`theme-switch`と同じ）。テーマのビルド: `list` はインストール済みテーマ、`check DIRECTORY` はインストール済みテンプレートに対するテーマ、`render ID [--variant sticky\|spaced] [--accent #RRGGBB] [--output DIRECTORY]`。詳細は [外観とテーマ](/docs/developer-guide/subsystems/appearance-and-themes/) を参照してください。 |
| `argvus i18n ...` | 処理中 | 翻訳: `get DOMAIN KEY [name=value...]`、`locale`、`list`、`validate [LOCALE]`。 |
| `argvus keys ...` | 処理中 | SSHキー管理。`gpg` はGPGサブコマンドのエイリアスです。 |
| `argvus gpg ...` | 処理中 | GPGキー: `list`、`status`、`generate`、`export-public`、`export-private`、`import`、`import-private`、`delete`、`edit`、`keyserver`。 |
| `argvus projects ...` | 進行中 | プロジェクトピッカー。ARGVUS Projects に選択したインターフェースで開きます（`--gui` または `--tui` で一回だけ選択）。 |
| `argvus ssh ...` | 進行中 | SSH ホスト選択。ARGVUS SSH に選択したインターフェースで開きます: `[--gui\|--tui]`、`open HOST`、`list`。`list` 以外は SSH サービス（`sshd.service` または `sshd.socket`）の起動が必要です。 |
| `argvus terminal ...` | 進行中 | ARGVUS端末プロファイル。 |
| `argvus system-monitor ...` | 進行中 | btopシステムモニター；`--gpu`はGPUのみのボックスを選択し、`--panel [--cpu|--mem|--gpu]`はそれをARGVUS TUIシェルに埋め込みます。 |
| `argvus du` | ヘルパー（端末アプリケーション） | 専用のKittyウィンドウでARGVUSディスク使用量アナライザーを開き、ncduを実行します。 |
| `argvus network ...` | 進行中 | NetworkManagerのステータスとコントロール（`networkctl`はエイリアスとして保持）。 |
| `argvus bluetooth ...` | 進行中 | Bluetoothのステータスとコントロール（`bluetoothctl`はエイリアスとして保持）。 |
| `argvus widget-telemetry block ...` | 進行中 | Taskbarのテレメトリーブロック。これはバーのホットパスです。 |
| `argvus widget-telemetry toggle ...` | 進行中 | テレメトリーブロックのオン・オフ切り替え、およびその順序。 |
| `argvus game-snake` | プライベート実行可能ファイル | ターミナル用のスネークゲームで、独立した`argvus-game-snake`プロジェクトのオプションパッケージです。ターミナル外で実行するとターミナルを開きます。 |
| `argvus connect` | プライベート実行可能ファイル | ARGVUS Connect（読み取りと書き込みができるフォルダーとしての Google ドライブ）。独立したオプションパッケージ`argvus-connect`に含まれます。インストールされていない場合、コマンドは停止し、インストール方法を表示します（`sudo pacman -S argvus-connect`）。形式: `argvus connect [--gui\|--tui\|status\|login\|logout\|mount\|unmount\|sync]`。 |
| `argvus todo` | プライベート実行可能ファイル | ARGVUS TODO（ローカル優先のタスク管理。プロジェクト、セクション、タスク）。GTK ウィンドウと TUI を備え、独立したオプションパッケージ`argvus-todo`に含まれます。インストールされていない場合、コマンドは停止し、インストール方法を表示します（`sudo pacman -S argvus-todo`）。形式: `argvus todo [--gui\|--tui\|quick-add\|backup\|backups\|verify\|restore\|export-json\|import-json]`。すべての引数は変更されずに渡されます。 |
| `argvus backup` | プライベート実行可能ファイル | ARGVUS Backup（restic を利用したバックアップツール。GTK ウィンドウと TUI を備え、独立したオプションパッケージ`argvus-backup`に含まれます）。インストールされていない場合、コマンドは停止し、インストール方法を表示します（`sudo pacman -S argvus-backup`）。形式: `argvus backup [--gui\|--tui\|quick\|presets\|run\|snapshots\|restore\|status]`。すべての引数は変更されずに渡されます。 |
| `argvus wellness` | プライベート実行可能ファイル | ARGVUS Wellness（目の休憩、水分補給、運動を知らせるリマインダー。GTK ウィンドウと TUI を備え、独立したオプションパッケージ`argvus-wellness`に含まれます）。インストールされていない場合、コマンドは停止し、インストール方法を表示します（`sudo pacman -S argvus-wellness`）。形式: `argvus wellness [--gui\|--tui\|status\|hydration\|break\|done\|snooze\|skip\|pause\|resume\|stats]`。すべての引数は変更されずに渡されます。 |
| `argvus viewer` | プライベート実行可能ファイル | ARGVUS Viewer。GTK ウィンドウで画像と PDF を表示するビューアーで、独立したパッケージ `argvus-viewer` に含まれ、`argvus` が依存関係としてインストールします。インストールされていない場合、コマンドは停止し、インストール方法を表示します（`sudo pacman -S argvus-viewer`）。形式: `argvus viewer [--fullscreen] [--slideshow] [--page NUMBER] [PATH...]`。すべての引数はそのまま渡されます。 |
| `argvus files` | プライベート実行可能ファイル | ARGVUS Files。GTK 4 ウィンドウを持つファイルマネージャーで、独立したパッケージ `argvus-files` に含まれ、`argvus` が依存関係としてインストールします。インストールされていない場合、コマンドは停止し、インストール方法を表示します（`sudo pacman -S argvus-files`）。形式：`argvus files [--select] [--split] [PATH...]`。すべての引数はそのまま渡されます。 |
| `argvus wallpapers [--gui\|--tui]` | ディスパッチャー → GTK ウィンドウまたはターミナルギャラリー | ARGVUS Wallpapers、壁紙ギャラリー。フラグなしでは、アプリケーションのインターフェースで ARGVUS Wallpapers に選ばれたインターフェースを開きます（既定はターミナルギャラリー）。`--tui` はターミナルギャラリー、`--gui` は GTK ウィンドウを、その回のみ開きます。 |
| `argvus firewall` | プライベート実行可能ファイル | ARGVUS Firewall。このコンピューターのファイアウォールで、GTK ウィンドウと TUI を備え、`argvus-firewall` パッケージから提供されます。コマンドを省略すると、ARGVUS Firewall に選択されたインターフェースを開きます。形式：`argvus firewall [--gui\|--tui]`、`on [--yes]`、`off`、`status [--json]`、`rules`、`apply FILE [--yes]`、`export`。 |
| `argvus control-center [page]` | ヘルパー（ターミナルアプリケーション） | コントロールセンターを開くか、すでに開いているウィンドウにフォーカスします。 |
| `argvus welcome [--if-needed]` | ディスパッチャ → コントロールセンター | コントロールセンター内の統合ウェルカムページを開きます。`--if-needed`は、ウェルカムがすでに表示、完了、または閉じられたユーザーの進行状況がない場合に一度だけ開きます。 |
| `argvus taskbar-calendar [args]` | GTK 4アプリケーション | デフォルトは`toggle`です。 |
| `argvus removable-devices [args]` | GTK 4アプリケーション | デフォルトは`menu`です。 |
| `argvus focus [--toggle] [--start\|--pause] [--x X --y Y] [--bar-bottom PX --bar-right PX]` | GTK 4アプリケーション | ARGVUSフォーカスポップアップ。セッションごとに1つのインスタンス。 |
| `argvus focus status --taskbar [--follow]` | 処理中 | FocusタスクバーインジケーターをTaskbar JSONとして出力します; `--follow`はGTKを読み込まずに変更をストリームします。 |
| `argvus capture ...` | プライベート実行ファイル | スクリーンショット、画面録画、テキスト読み取り、キャプチャ履歴。下の「ARGVUS Capture」を参照してください。 |
| `argvus clock [--toggle] [--background] [--page PAGE] [--x X --y Y] [--bar-bottom PX --bar-right PX]` | GTK 4アプリケーション | ARGVUS時計ポップアップ。各セッションにつき1つのインスタンス; `--background`はポップアップなしでアラームを有効にします。 |
| `argvus loading-theme ...` | `splash`を`/usr/lib/argvus/loading-theme/splash`でパッケージ化 | 直接のセッションリロードのオーバーレイ; テーマ切り替えは使用しません。 |
| `argvus session`, `start`, `tty`, `sessionctl` | プライベート実行ファイル | セッションのエントリーポイントおよびセッションコントローラー。 |
| `argvus greeter`, `greeter-session`, `greeter-tui`, `greeter-setup` | プライベート実行ファイル | グリーターのエントリーポイント。 |
| `argvus accounts` | プライベート実行ファイル | アカウントツール。 |
| `argvus launcher`、`snippets`、`git` | プライベート実行ファイル | ランチャーおよびピッカーツール。 |
| `argvus tui-terminal` | プロセス内 | TUIアプリケーション用ターミナルラッパー。 |
| `argvus sensors` | プロセス内 | `sensors -j`からのライブ温度概要。 |
| `argvus virtualization [environment]` | プロセス内 | このマシンのハイパーバイザーを表示します。物理ハードウェアでは `none` です。`environment` は仮想マシン用のセッション変数を表示します (`ARGVUS_VIRTUALIZATION`、`ARGVUS_VM_RENDERER`、`AQ_NO_MODIFIERS`、ソフトウェアレンダリングの場合は `LIBGL_ALWAYS_SOFTWARE` と `ARGVUS_LOW_POWER`)。[仮想マシン](/docs/user-guide/virtual-machines/) を参照してください。 |
| `app-profiles-yazi-keymap` | プライベート実行ファイル | キーマップヘルパー。 |
| `argvus notifications`、`displayctl`、`taskbar-actions` | プライベート実行ファイル | 通知、ディスプレイおよびタスクバーの操作。 |
| `argvus setup [options]` | プロセス内 | パッケージされたデフォルトをユーザー設定にコピーします。詳細は下記参照。 |

通知インジケーターは `argvus notifications taskbar --follow` で Dunst の「通知を停止」モードを監視します。イベントによる監視が利用できない場合、タスクバーは既存の状態確認コマンドを 2 秒ごとに実行します。

録画インジケーターは `argvus capture video status --taskbar --follow` から状態を受け取ります（変更ごとに JSON を 1 行出力）。イベント監視が利用できない場合、タスクバーは `argvus capture video status` を毎秒実行します。

引数は、スペースや空の値を含めて変更されずに転送されます。標準入力、出力、エラー、シグナル、および終了ステータスは、実行されるコマンドに属します。未知の名前の場合、`argvus --help` を実行するヒントと共に失敗します。プロセス内で実行されるコマンドは、無効な UTF-8 である引数を受け入れず（終了ステータス 2）、変更された値を渡すことはありません。別のプログラムを実行するコマンドは、バイトを変更せずに受け取ります。

## フラグとエイリアス

これらの名前は、キーバインディング、デスクトップエントリ、および古いスクリプトが引き続き動作するように存在します。新しいコードでは、サブコマンド形式を優先してください。

| フラグまたはエイリアス | 同等 |
| --- | --- |
| `--control-center`, `--about`, `--default-apps` | `control-center` (`about` および `apps` ページ付き) |
| `--printers`, `argvus printers` | `control-center printers` |
| `--displays`, `--monitors` ページ | `control-center displays` |
| `--network-interfaces` | `control-center network interfaces` |
| `--system-monitor`, `--terminal`, `--game-snake` | `system-monitor`, `terminal`, `game-snake` |
| `--calendar`、`--removable-devices`、`--storage` | `taskbar-calendar`、`removable-devices` |
| `--focus`、`--clock` | `focus`、`clock` |
| `--spf`、`--superfile` |ファイルマネージャー (`spf`) |
| `--yazi`、`--yazy` |ファイル ブラウザ (`yazi`) |
| `--setup` | `setup` |
| `--start-desktop` | `tty` を開始します (引数は転送されません)。
| `--version`、`-V`、`version` |プリント `ARGVUS <version>` |
| `help`、`--help`、`-h` |使用法を出力します |
| `networkctl`、`bluetoothctl` | `network`、`bluetooth` |
| `widget-telemetry-toggle`、`widget-telemetry-block` | `widget-telemetry toggle`、`widget-telemetry block` |
| `theme-switch` | `config theme-apply` |
| `effects-toggle` | `config effects` |

コントロール センターは、従来のページ フラグを最初の引数として受け入れ、それらをページ名にマップします。例: `--apps` は `apps` に、`--keyboard-layout` は `locale` に、`--hostname` は `system` になります。

## Hyprland スクリプト コマンド

これらはパッケージ化されたスクリプトを実行し、Hyprland の設定で使用されます:

`ARGVUS Keybindings-hypr`、`ARGVUS Keybindings-launcher`、`scratchpad`、`spaces-switch`、`emoji-picker`、`toggle-sidebar`、`brightness-switch`、`toggle-mode`、`keep-awake [status|status-json|on|off|toggle]`、`hypr-power-menu`。

`argvus hypr-screenshot` は `argvus capture` の旧名で、そのオプションは `argvus capture` に変換されます。ユーザー設定にある `hypr-screenshot.sh` のコピーは、このルートだけを置き換えます。下の「ARGVUS Capture」を参照してください。

ユーザーの設定にあるスクリプトは、パッケージ化されたものを上書きします。検索の順序は、hyprland. 検索順序: ユーザーの設定コピー、次に ARGVUS データコピー、次にステートコピー、次に生成されたコピー、そして最後に  `hyprland.lua` `/usr/share/argvus` の下にあるパッケージ化ファイルです。

## ARGVUS Emoji

`.desktop`: `/usr/share/applications/argvus-emoji.desktop` · `Exec=argvus emoji-picker` · `Icon=argvus-emoji`.

`argvus emoji-picker` (`Super + .`). ←↑↓→  Tab   / 名前またはキーワードで検索   Enter 挿入   Ctrl+C コピー   Ctrl+D お気に入り   Esc.

最初は「すべて」が選択されます。左右の矢印キーでカテゴリを切り替えます。ターミナル版（`--tui`）では、Tab でフォーカスがリスト、挿入、コピー、お気に入りの順に移動し、Shift+Tab で逆方向に戻ります。Enter でフォーカスのあるボタンを実行し、リストからは絵文字を挿入します。ボタンにフォーカスがあるときは、左右の矢印キーで肌の色を選べます。上下の矢印キーで絵文字の一覧を移動します。

## 例

```sh
argvus control-center displays
argvus taskbar-calendar toggle
argvus widget-telemetry block header system
argvus widget-telemetry toggle status
argvus i18n get widget-telemetry label.device
argvus config get /appearance/theme
argvus network status
argvus bluetooth status
argvus gpg list
```
## セットアップ

`argvus setup`は、`/usr/share/argvus/<app>`から`~/.config/argvus/data/<app>`にパッケージ化されたデフォルトをコピーするので、カスタマイズが可能です。パッケージ化されたファイルを編集することは決してありません。

```sh
argvus setup --copy <app>          # copy one packaged app
argvus setup --copy-all            # copy every packaged app directory
argvus setup --copy <app> --force  # back up the existing destination first
argvus setup --copy <app> --dry-run
```
すでに存在する宛先は報告され、そのままにされます。ただし、`--force` が指定されている場合は例外です。`--force` が指定されている場合は、コピーの前に既存のディレクトリが `<name>.bak-<timestamp>` に名前変更されます。

`argvus` アプリは特別です：パッケージ化されたディレクトリの内容を設定ルートにコピーします。セットアップの実行時には設定ルートがすでに存在するため、現在のコードでは `--copy argvus` に `--force` が必要です。

セットアップは、何かを変更する前にすべてのオプションを検証します。無効なアプリ名（空、`.` で始まる、または `/` を含む）は拒否されます。

## セッションとリロード

`SUPER + SHIFT + R` は `argvus sessionctl reload` を実行します。セッションコントローラーは生成された設定を適用し、自分が管理するコンポーネントのみを再起動します。ホームディレクトリに `/usr/share/argvus` をコピーすることはなく、破損した JSON ファイルを置き換えることもありません。

## ナイトライト

「デスクトップと入力 > ディスプレイ > ナイトライト」を開くか、`argvus control-center displays night-light`を実行してください。温度、手動起動、および固定ローカルスケジュールは`argvus config display night-light`で設定できます。[Night Light](/docs/user-guide/night-light/)でコマンド、状態、および実行時要件を参照してください。

`argvus tui-terminal --frame TITLE FOOTER COMMAND [ARG...]`は、共有されたARGVUSターミナルフレーム内でインタラクティブなコマンドを実行します。Ctrl+Eでフレームを閉じます。呼び出し元がローカライズされたフッターを提供します。これはターミナル内で使用するか、`argvus tui-terminal --term kitty -- ...`に渡されるコマンドとして使用します。 フレームは常にマウスを取り込み、10,000行の履歴を保持します。コマンドがマウスレポートを要求している場合、フレームはクリック、ドラッグ、ホイールのイベントをコマンドに転送します。それ以外では、ホイールはメイン画面のコマンドのフレーム履歴をスクロールし（ヘッダーに戻った行数 ↑ N を表示）、全画面のコマンドには矢印キーを送ります。左ボタンのドラッグは内容領域のテキストを選択し、ボタンを離すとクリップボードにコピーします。キー入力や貼り付けでライブ画面に戻ります。

`argvus tui-terminal --term kitty --profile ai-agents`は、隠しタブとクリップボードショートカットのみを持つ専用のKitty構成を使用します。呼び出し元がコマンドとタイトルを提供し、ウィンドウの配置はクラス`argvus-ai`のHyprlandルールによって管理されます。

## ランチャーと検索

`argvus control-center launcher` · `argvus launcher`

`argvus config get /launcher --effective`

検索を設定: お気に入り, 最近のファイルを表示, ファイル名を索引化, 索引対象フォルダー, 除外フォルダー, 索引化を一時停止, 隠しファイルを含める, アニメーションを減らす.

`argvus launcher-engine serve`: JSON Lines. `argvus control-center --search-catalog`: JSON. `argvus control-center --search-id ID`. `argvus projects list --resolved`.

アプリケーションランチャーから開く: **ARGVUS Theme Selector** · **ARGVUS Layout Mode**.

**ARGVUS Layout Mode** (`argvus layout-mode-menu`) (SUPER + Shift + M). レイアウトモード、ウィンドウの配置、タスクバーの位置を選択します。 **Tab**: Sticky / Spaced ⇄ Tile / Floating · Top / Bottom. **↑ / ↓ / ← / →**: 選択. **Enter**: 適用. **Esc**: 閉じる. レイアウトを適用しても現在の壁紙は保持されます。

テーマとモードの選択画面内で進行状況を表示し、セッションのスプラッシュは表示しません。再読み込み前にタスクバーの最終位置を準備し、必要な再起動を1つのsystemdトランザクションにまとめます。

`argvus-lifecycle` · `SUPER + Esc`

`argvus lock` · Hyprlock

ARGVUS Lifecycle はウィンドウの有効な角丸半径と Hyprland の全体ぼかし設定に従います。アニメーションが有効な場合は常にフェードします。

Lifecycle を開いている間は、すべてのモニターでデスクトップのクリックとスクロールを遮断し、Hyprland の通常のショートカットを一時停止します。

## ARGVUS Keybindings

`argvus keybindings` · `SUPER + Shift + ?`

`↑ / ↓` 移動 · `Tab` パネル切替 · `/` 検索 · `Esc` 閉じる

パネルの角の丸みは、コントロールセンターまたはモードセレクターの設定に従います。

**ARGVUS クリップボード** · `argvus clipboard` · `Super + H` · `↑` `↓` (移動) · `/` (検索) · `Enter` (コピー) · `Delete` (履歴を消去) · `Esc` (閉じる)

**ARGVUS クリップボード (TUI)** · `argvus clipboard --tui` · `↑` `↓` (移動) · 入力 (検索) · `Enter` (コピー) · `Ctrl+D` (履歴を消去) · `Esc` (閉じる)

**ARGVUS ロックまでの時間** · `argvus idle-timeout` · `Super + Shift + L` · `↑` `↓` (移動) · `Enter` (選択) · `Esc` (閉じる)

**ARGVUS 天気** · `argvus weather` · `Super + Shift + W` · 現在 · 今後24時間 · 7日間

- `argvus weather --gui` · 時間別 / 日別 · Tab タブ · ←/→ 移動 · R 更新 · L 場所 · U 温度の単位 · Esc 閉じる
- `argvus weather --tui` · 現在 / 今後24時間 / 7日間 · `Tab` / `← →` タブ · `↑ ↓` スクロール · `R` 更新 · `L` 場所 · `Esc` 閉じる

場所 · `argvus weather-location`

**操作** → **温度の単位** · `Enter` · °C ↔ °F

## ARGVUS パスワード生成

**ARGVUS パスワード生成** · `argvus password-generator` · `Super + Shift + P` · ランチャー → **ARGVUS Password Generator**

Control Center → 外観 → 申請スタイル → アプリケーションのインターフェース → ARGVUS Password Generator · TUI (既定) / GTK

- **ランダム** · 8–100 文字数 · 数字 · 記号
- **単語** · 3–20 区切り数 · 先頭を大文字にする · 単語を省略しない
- **PIN** · 3–12

`↑` `↓` / `Tab` 移動 · `←` `→` パスワードの種類を選択 / 文字数 / 区切り数 · `Enter` / `Space` トグル

`C` **パスワードをコピー** · `R` **パスワードを再生成** · `Esc` 閉じる

### ARGVUS Emoji / ARGVUS Clipboard

```sh
argvus emoji-picker --tui
argvus emoji-picker --gui
argvus clipboard --tui
argvus clipboard --gui
```

### ARGVUS Launcher (TUI)

```sh
argvus launcher --tui
argvus launcher --gui
```

### ARGVUS AI Agents / ARGVUS Removable Devices (TUI)

```sh
argvus ai-agents --tui
argvus-ai uninstall --tui
argvus removable-devices --tui
argvus removable-devices --tui devices
```

Enter キーを押すと、エージェントが別ウィンドウで開き、セレクターが閉じます。

### ARGVUS Calculator (TUI)

```sh
argvus calculator --tui
argvus calculator --gui
```

- `F2` · ⚙
- `F3` · 履歴

### ARGVUS Snippets (TUI)

```sh
argvus snippets --tui
argvus snippets --gui
```

### ARGVUS Wallpapers (TUI)

```sh
argvus wallpapers --tui
argvus wallpapers --gui
```

矢印キーで選択を移動し、`/` または入力で検索、`Enter` で選択、`Tab` で検索とグリッドを切り替え、`Esc` で検索を消去してから戻り、最後に閉じます。

### ARGVUS TUI

ARGVUS の TUI アプリは、タブのないフローティングウィンドウとして中央に開きます。透過とぼかしが有効な場合、ランチャーの背景がぼけます。

**ARGVUS Emoji (TUI)** · 110 × 28 セル

`Enter` 挿入 · `Ctrl+C` コピー

カテゴリ、絵文字、その星、またはボタンをクリックできます。マウスホイールでリストをスクロールします。

## ARGVUS Capture

```text
argvus capture
argvus capture image [region|window|monitor|all] [--delay SECONDS] [--cursor] [--copy|--save|--annotate]
argvus capture video [toggle|stop|status] [region|window|monitor]
argvus capture text [region|window|monitor] [--lang LANGUAGE] [--stdout]
argvus capture history [--gui|--tui]
argvus capture video status --taskbar --follow
```

`argvus capture` はオーバーレイを開きます。`region` は対応するモードでオーバーレイを開きます。`window`、`monitor`、`all` はすぐに実行されます。`image` は画像を撮影し、`video toggle` は録画を開始または一時停止し、`text` は文字を読み取ります。`video stop` は録画を保存します。`video status` は状態を 1 行で出力し、`video status --taskbar --follow` はタスクバー用に状態を流します。`history` は、`--gui` や `--tui` を指定しない場合、外観で選んだインターフェースで履歴を開きます。

`--delay` は `0`、`3`、`5`、`10` 秒を受け付けます。`argvus capture --help` で使い方を表示します。キー、設定、ファイルは [ARGVUS Capture](/docs/components/argvus-capture/) で説明しています。

## OCR · Tesseract

```text
argvus ocr
argvus ocr --active-window --stdout
argvus ocr --lang por
argvus ocr --region '0,0 800x600' --stdout
argvus ocr languages
argvus ocr languages --json
argvus ocr language por
```

モデルコードを `--lang` に指定すると、そのキャプチャにのみ適用されます。保存済みの設定は変わりません。

`tesseract` · `tesseract-data-eng` · `tesseract-data-por` · `grim`

対象を指定せずに `argvus ocr`（`--active-window` や `--region` なし）を実行すると、ARGVUS Capture で範囲を選択します。範囲は ARGVUS Capture の文字モードで選びます。`slurp` は使用しません。

## Orca · AT-SPI

```text
argvus accessibility reader
argvus accessibility reader start
argvus accessibility scale
argvus accessibility scale MONITOR VALUE
argvus accessibility contrast on
argvus accessibility contrast off
argvus accessibility motion on
argvus accessibility motion off
argvus accessibility motion
```

## 音声入力 · whisper.cpp


```text
argvus dictation language pt
argvus dictation toggle
argvus dictation stop
argvus dictation cancel
argvus dictation status
```

`auto` · `en` · `pt`

`argvus dictation model import FILE`

**音声認識** · GTK / TUI. 文字起こしの表示形式はアプリケーションインターフェースで選択できます。録音表示には GTK を使います。

- GTK · `Enter` 停止 · `Esc` キャンセル
- GTK / TUI · `Enter` コピー · `Esc` 閉じる
  > 文字起こしをコピーしていません。ウィンドウを閉じますか？

マイクがミュートされています。音声入力を使うにはミュートを解除してください。

### 支援ツール · `argvus-assistive-tools`

- スクリーンリーダー (Orca) · `Super+Ctrl+S` · `argvus screen-reader toggle`
- 音声認識 (Whisper) · `Super+Ctrl+D` · `argvus dictation toggle`

Orca が実行中の場合、ARGVUS の表示言語を変更すると自動で再起動します。
