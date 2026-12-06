# ARGVUS Ferret

`argvus-ai` で ARGVUS Ferret が利用可能な場合、AI エージェントメニューに最初に表示されます。

ARGVUS Ferret は、ローカルの言語モデルと対話するためのターミナルアプリです。GGUF モデルは llama.cpp で、Ollama にインストールしたモデルは Ollama で実行します。推論はコンピューター内で完結します。Ferret はループバックインターフェースだけでランタイムと通信し、Ollama のクラウドモデルは使用しません。

```bash
argvus ferret
argvus ferret --workspace /path/to/project
argvus ferret --help
argvus ferret -p "コミットされていない変更をレビューして" --agent reviewer --permission read-only
```

`--workspace` を指定すると、Plan と Build が読み書きできるプロジェクトディレクトリを開いて起動します。ランチャーなどターミナル以外から起動した場合は、ターミナルウィンドウで開きます。

## パッケージ

| パッケージ | 必須 | 内容 |
|---|---|---|
| `argvus` | はい | `argvus ferret` コマンド。`llama-cpp`、`ollama` 0.40 以降、`bubblewrap` に依存します。 |
| `argvus-ai` | はい | Ferret を有効にし、ランチャーと AI メニューに追加します。ない場合、`argvus ferret` はインストール方法を表示して終了します。 |
| `llama-cpp` | はい | GGUF モデルを実行する `llama-server` と `llama-cli`。 |
| `ggml` | はい | llama.cpp のテンソルライブラリと CPU バックエンド。`llama-cpp` と一緒にインストールされます。 |
| `ollama` | はい | Ollama ランタイムと `ollama` コマンド。 |
| `bubblewrap` | はい | Build が実行するコマンドのサンドボックス。 |

```bash
sudo pacman -S --needed argvus-ai llama-cpp ollama
```

GPU バックエンドがない場合、どちらのランタイムも CPU で動作します。`argvus-ai` を削除しても会話とモデルは残ります。

## GPU アクセラレーション

### Vulkan を使う llama.cpp

Vulkan は AMD、Intel、NVIDIA の GPU で動作します。llama.cpp の Vulkan バックエンド、Vulkan ローダー、GPU のドライバーをインストールします。

| パッケージ | 用途 |
|---|---|
| `ggml-vulkan` | llama.cpp の Vulkan バックエンド。`ggml` と `vulkan-icd-loader` に依存します。 |
| `vulkan-icd-loader` | Vulkan ローダー。インストール済みの Vulkan ドライバーを見つけます。 |
| `vulkan-radeon` | AMD GPU 用の Vulkan ドライバー。 |
| `vulkan-intel` | Intel GPU 用の Vulkan ドライバー。 |
| `nvidia-utils` | プロプライエタリドライバーを使う NVIDIA GPU 用の Vulkan ドライバー。 |
| `vulkan-nouveau` | オープンな Nouveau ドライバーを使う NVIDIA GPU 用の Vulkan ドライバー。 |
| `vulkan-tools` | 任意。ドライバーを確認する `vulkaninfo` を含みます。 |

```bash
sudo pacman -S --needed ggml-vulkan vulkan-icd-loader vulkan-radeon   # AMD
sudo pacman -S --needed ggml-vulkan vulkan-icd-loader vulkan-intel    # Intel
sudo pacman -S --needed ggml-vulkan vulkan-icd-loader nvidia-utils    # NVIDIA
```

GPU が認識されているか確認します:

```bash
vulkaninfo --summary
llama-server --list-devices
```

```text
Available devices:
  Vulkan0: NVIDIA GeForce GTX 750 Ti (2294 MiB, 1030 MiB free)
```

Ferret では `/devices` で同じ一覧、llama.cpp と Ollama のバージョン、システムメモリを確認できます。デバイスと、そこに置くモデルのレイヤー数を指定します:

```text
/set --device=Vulkan0 -ngl=all
```

モデルがビデオメモリに収まらない場合は、`-ngl=20` のようにレイヤー数を減らします。残りのレイヤーは CPU で実行されます。`--device=none` は CPU だけを使います。デバイスを指定しない場合は llama.cpp が選びます。その状態で `llama-server` が起動しないときは、Ferret が `--device=none` または特定のデバイスを提案します。

`ggml` には、ほかに次の任意バックエンドがあります: `ggml-cuda`（NVIDIA CUDA）、`ggml-hip`（AMD ROCm）、`ggml-blas`（CPU 上の BLAS）、`ggml-openvino`（OpenVINO）。

### Ollama

`ollama-vulkan` は Ollama に Vulkan アクセラレーションを追加します。`ollama` と `vulkan-icd-loader` に依存し、上記と同じドライバーを使います。Arch Linux には NVIDIA CUDA 用の `ollama-cuda` と AMD ROCm 用の `ollama-rocm` もあります。

```bash
sudo pacman -S --needed ollama-vulkan
```

Ferret は `127.0.0.1:11434` の Ollama サービスを使います。動いていない場合は、クラウドモデルを無効にし、一度に読み込むモデルを 1 つにして `ollama serve` を起動し、Ferret の終了時に停止します。Ollama を常に動かしておくには `sudo systemctl enable --now ollama` でサービスを有効にします。GPU に置くレイヤー数は Ollama が決めます。`/set -ngl=N` で Ollama モデルの `num_gpu` を指定できます。

### 例: GTX 750 Ti

GTX 750 Ti（2 GiB）と Qwen2.5 3B Q4_K_M では、`Vulkan0`、GPU レイヤー 3、スレッド 4、コンテキスト 2048、温度 0.7 を使います:

```text
/set --device=Vulkan0 -ngl=3 -t=4 -c=2048 --temp=0.7
```

llama.cpp で同じ値を指定すると `llama-cli -m model.gguf --device Vulkan0 -ngl 3 -t 4 -c 2048 --temp 0.7` になります。同じ値なら、Ferret が表示する速度は `llama-cli` と一致します。

## モデルの入手

llama.cpp で Hugging Face から GGUF モデルをダウンロードします。`-hf` オプションは、初回にリポジトリと量子化を llama.cpp のキャッシュへダウンロードします:

```bash
llama-cli -hf bartowski/Qwen2.5-1.5B-Instruct-GGUF:Q4_K_M
```

Ollama のモデルをダウンロードします:

```bash
ollama pull qwen2.5-coder:1.5b
```

`/model` または `Alt+M` でモデル選択を開きます。一覧に表示されるのは次のとおりです:

- モデルディレクトリ内の GGUF ファイル（既定は `$XDG_DATA_HOME/argvus/ferret/models/`、`/storage` で変更）
- `~/.cache/huggingface/hub`、`~/.cache/llama.cpp`、`$HF_HUB_CACHE` または `$HF_HOME/hub` 内の GGUF ファイル
- `/import` で追加した GGUF ファイル
- 実行中の Ollama のモデル

分割された GGUF モデルは、すべてのパートがそろっている場合にだけ、最初のパートとして 1 回表示されます。現在のモデルには点が付きます。2 列目には GGUF の説明または Ollama の情報が表示されます。文字を入力すると絞り込み、Enter で選択、Esc で閉じます。GGUF の絶対パスや Ollama のモデル名を直接入力することもできます。Ferret はローカルの Ollama モデルだけを使います。`:cloud` または `-cloud` で終わる名前は使用できません。

## モード

| モード | 動作 |
|---|---|
| Chat | 既定のモード。`llama-cli` や `ollama run` と同じく、メッセージと設定した値だけを送信します。ツールや Ferret からの指示は含みません。 |
| Plan | プロジェクトのファイルを一覧・検索・読み取りし、Markdown の計画で回答します。`!` コマンドは使えません。 |
| Build | 権限レベルに従ってファイルを作成・変更し、コマンドを実行します。 |

フッターに現在のモードが表示されます。Shift+Tab で順に切り替え、`/chat`、`/plan`、`/build` で直接選べます。会話ごとにモードが保存され、以前の会話は Chat で開きます。計画の提示後、F6 で Build に移って実施し、F7 で計画を続けます。Plan と Build ではエージェントが応答します。「エージェント」を参照してください。

セッション内でモデルを使う最初の Plan または Build のターンで、Ferret はモデルのサイズを確認します。GGUF メタデータのパラメータ数（`general.parameter_count` または `general.size_label`）、Ollama が報告するパラメータサイズ、またはモデル名中のサイズ（`3B` など）を使います。パラメータ数が 70 億未満のモデルには、セッション内でモデルごとに 1 回、Plan と Build のファイルツールで失敗する可能性があり、Chat モード（Shift+Tab または `/chat`）が最適であることを示す警告を表示します。Plan と Build は引き続き使えます。ヘッドレスモードでは、警告は他の警告と同様に標準エラー出力に出力されます。

### ツール

モデルは次のツールでプロジェクトを扱います。Plan では最初の 4 つと `delegate` を使えます。

| ツール | 内容 |
|---|---|
| `read` | テキストファイルを行番号付きで一度に 400 行読みます。続きはモデルが `offset` と `limit` で指定します。 |
| `grep` | プロジェクト、ディレクトリ、またはファイルから正規表現を検索し、`パス:行: テキスト` 形式で最大 200 件返します。 |
| `glob` | `src/**/*.rs` のようなパターンでファイルを探します。 |
| `list` | ディレクトリを最大 3 階層のツリーで表示します。 |
| `edit` | ファイル内の正確なテキストを置き換えます。モデルは事前にファイルを読む必要はありません。モデルがすべての出現箇所の置換を指定しない限り、テキストは 1 回だけ現れる必要があります。モデルが読んだ後に変更されたファイルは拒否されます。空のファイルは、モデルが空の `old_string` を渡したときに埋められます。 |
| `write` | 足りないディレクトリを含めてファイルを作成するか、モデルが読み書きしたファイル全体を置き換えます。既存の空のファイルには直接書き込みます。モデルが読んでいない既存のファイルは拒否されます。2 KiB 以下であれば内容がモデルに返され、同じ呼び出しを繰り返すと置き換えられます。それより長いファイルは先に読む必要があります。 |
| `delete` | ファイルを削除します。 |
| `shell` | 「権限」で説明するとおりにコマンドを実行します。 |
| `delegate` | 「エージェント」で説明するとおりに、別のエージェントにタスクを任せます。 |

同じ会話の前のターンで `write` または `edit` によって Ferret が作成または変更したファイルは、ディスク上の内容が変わらない限り読み込み済みとして扱われます。そのため、モデルは再読み込みせずに変更できます。モデルが読んでいないファイルに `edit` を行っても、ファイル全体が読み込み済みになるわけではありません。

`grep` と `glob` は `.gitignore` と `.ignore` で除外されたファイルとバイナリファイルをスキップします。どのツールもシンボリックリンクをたどらず、`.git` に入りません。`list`、`grep`、`glob` は `target` と `node_modules` もスキップします。モデルが受け取る結果は 1 件あたり最大 16 KiB です。

### ARGVUS と MCP のツール

`/usr/bin/argvus` がインストールされていると、モデルは次のツールも使えます。

| ツール | 内容 | Plan |
|---|---|---|
| `argvus__theme_list` | インストール済みのデスクトップテーマを一覧表示します（`argvus theme list`）。 | 可 |
| `argvus__theme_check` | プロジェクト内のテーマディレクトリを検査します（`argvus theme check`）。 | 可 |
| `argvus__diagnostics` | パッケージのファイル、失敗したサービス、セッション、Hyprland の設定エラーを検査します（`argvus update verify`）。 | 可 |
| `argvus__theme_apply` | インストール済みのテーマを適用します（`argvus theme apply`）。 | 不可 |

MCP サーバーのツールは `mcp__サーバー__ツール` という名前になります。サーバーは ARGVUS の設定でのみ構成でき、`~/.config/argvus/config/extensions.json` の `ferret.mcp` に記述します。プロジェクトからは追加できません。

```json
{
  "ferret": {
    "mcp": {
      "files": { "command": "mcp-server-filesystem", "args": ["/home/me/notes"], "env": {}, "enabled": true }
    }
  }
}
```

Ferret は有効なサーバーを最初の Plan または Build のやり取りで起動し、標準入出力で通信します。サーバー名には英字、数字、`-` を使えます。設定が変わるとサーバーは再起動し、起動できなかったサーバーは警告に表示されて除外されます。サーバーが読み取り専用と示したツールは、Plan でも確認なしで実行されます。それ以外の MCP ツールと `argvus__theme_apply` はサンドボックスの外で動作するため、Build でのみ使え、権限がフルアクセスでない限り確認を求めます。

プロジェクトのエージェントの `tools` フィールドでは、`mcp__files__` や `argvus__` のように `__` で終わる名前を書くと、その名前で始まるすべてのツールを許可できます。

### プロジェクトのフック

`AGENTS.md` があるプロジェクトでは、`.agents/hooks.json` にツール呼び出しの前後で実行するコマンドを書けます。

```json
{
  "post_edit": ["cargo fmt -- {path}"],
  "pre_shell": ["./scripts/check-command {command}"]
}
```

- `post_edit` のコマンドは、`edit`、`write`、`delete` がプロジェクトのファイルを変更した後に実行されます。`{path}` はそのファイルです。モデルは各フックが成功したかどうかと、失敗したフックの出力を受け取ります。
- `pre_shell` のコマンドは、各 `shell` 呼び出しの前に実行されます。`{command}` はそのコマンドです。失敗したフックは呼び出しを止め、モデルはその出力を受け取ります。

値はシェル用に引用符で囲まれます。フックは `shell` 呼び出しと同じく、サンドボックス内で同じ権限と承認のもとに実行され、承認には `hook` と表示されます。無効なファイルは警告を出して無視されます。

## エージェント

エージェントは、専用のツールと制限を持つ指示の集まりです。既定では Plan で `planner`、Build で `coder` が応答し、F6 は計画を常に `coder` で実施します。Chat ではエージェントを使いません。

| エージェント | モード | ツール | 役割 |
|---|---|---|---|
| `planner` | Plan | すべて | 各ステップで変更するファイルを含め、ステップごとの実装計画を書きます。 |
| `coder` | Build | すべて | 変更を実装し、プロジェクトのテストで確認します。 |
| `explorer` | Plan | `read`、`grep`、`glob`、`list` | コードのどこでどのように処理しているかを `パス:行` を添えて答えます。 |
| `reviewer` | Build、読み取り専用 | `read`、`grep`、`glob`、`list`、`shell` | コミットされていない Git の変更を、バグ、セキュリティ上のリスク、`AGENTS.md` 違反の観点で確認します。 |
| `packager` | Build | すべて | Arch Linux のパッケージングを保守します: `PKGBUILD`、`.SRCINFO`、`makepkg`、`namcap`。 |
| `committer` | Build、読み取り専用 | `read`、`grep`、`glob`、`list`、`shell` | ステージされた変更の Conventional Commit メッセージを、コミットせずに書きます。 |

F6 と F7 の対象になる計画を返すのは `planner` だけです。`reviewer` と `committer` は、`shell_allow` にない Git コマンドの前に毎回確認します。例: `git diff`、`git status`。

- `/agent 名前` で、以降の Plan と Build のターンにそのエージェントが応答し、そのモードを選びます。会話はエージェントを保存し、フッターのモードの横に表示します。名前なしの `/agent` で `planner` と `coder` に戻ります。
- `/agents` はエージェントを由来と説明付きで一覧表示し、現在のエージェントに印を付け、使えないプロジェクトのファイルを示します。
- `#名前 タスク` は 1 回のメッセージをエージェントに送ります。モデルにはタスクだけが届き、ターンはエージェントのモード、なければ会話のモード (Chat では Plan) を使います。プロンプトの先頭で `#` を入力するとエージェントの候補が出ます。名前がエージェントでない場合、メッセージは書いたとおりに送られます。

### プロジェクトのエージェント

`AGENTS.md` があるプロジェクトでは、`.agents/agents/名前.md` ファイルがエージェントを追加するか、同名の組み込みエージェントを置き換えます。Ferret はこのファイルをプロジェクト内からのみ、シンボリックリンクをたどらずに最大 32 KiB 読みます。

```markdown
---
name: docs
description: Updates the documentation of a change
tools: [read, grep, glob, list, edit, write]
mode: build
permission: ask
model: qwen2.5-coder:7b
max_steps: 24
temperature: 0.3
---
You update the Markdown pages under docs/.
```

| フィールド | 値 |
|---|---|
| `name` | 必須。`.md` を除いたファイル名: 英字、数字、`-`、`_`、最大 64 文字。 |
| `description` | 必須。1 行。モデルはこれを読んでタスクを任せる相手を選びます。 |
| `tools` | `delegate` を含むツール名。`[a, b]`、`- ` で始まる行、またはカンマ区切り。省略するとモードのすべてのツール。 |
| `mode` | `plan` または `build`。 |
| `permission` | `ask`、`auto`、`full`、`read_only` のいずれか。 |
| `model` | Ollama のモデル名、または GGUF ファイルの絶対パス。省略すると会話のモデル。 |
| `max_steps` | 1〜1024。 |
| `temperature` | 0〜5。 |

frontmatter の後のテキストがエージェントの指示で、空にはできません。その他のフィールドは無視されます。エージェントがセッションで許可された以上の権限を得ることはありません。`plan` のエージェントはファイルを変更せず、Plan のターンは読み取り専用のままで、`permission` は `/permissions` のレベルをより厳しくすることしかできません。エージェントが別のモデルを使う場合、Ferret は警告を表示し、そのターンのためにそのモデルを読み込みます。

### タスクの委任

`delegate` で、エージェントは自己完結したタスクを別のエージェントに任せます。委任先のエージェントは会話なしで始まり、自分の指示とタスクだけを受け取ります。呼び出し元のターンと自分のファイルの制限内で動き、さらに委任することはできません。そのステップは呼び出しの下に表示され、Ctrl+T で展開しない限り最後の 3 つだけが表示されます。承認の確認はそのエージェント名で始まります。呼び出し元は最終的な回答 (最大 2 KiB) と、`edit`、`write`、`delete` で変更したファイルを受け取ります。コマンドで変更されたファイルは一覧に含まれません。

## キーボード

| キー | 操作 |
|---|---|
| Enter | 送信 |
| Shift+Enter、Alt+Enter、Ctrl+J | 改行 |
| ↑ / ↓ | 送信したプロンプト（すべての会話から）。最新より下で入力中の下書きを復元 |
| Home / Ctrl+A、End / Ctrl+E | 行頭 / 行末 |
| Shift+Tab | Chat / Plan / Build |
| Alt+M | モデル選択 |
| Alt+S | 推論の設定 |
| ← | スレッドセンター：Tab で状態による絞り込み、g でプロジェクトごとのグループ表示。開く・作成・削除は実行中の応答が終わるまで待機 |
| F2 | 警告: k 保持 · Esc 破棄 · Ctrl+O コピー |
| F3 | テキスト検索 |
| Ctrl+T | コマンドとツールの出力、推論を展開 |
| PgUp / PgDn | 会話をスクロール |
| Ctrl+O | 最後の回答を Markdown でコピー |
| y / n / a / s | ツールの承認時: 許可、理由を付けて拒否（任意）、このツールを常に許可、ターンを停止 |
| F6 / F7 | 計画またはファイル操作を承認 / 拒否 |
| Esc | 回答またはコマンドを中断 |
| Ctrl+C / Ctrl+C Ctrl+C | 入力を消去 / 終了 |
| Ctrl+D × 2 | 会話を削除 |
| ? | キーボードショートカット |

入力欄は自動で折り返し、最大 6 行まで広がります。`/` でコマンドを絞り込み、Tab で補完できます。会話には整形された Markdown が構文の色分け付きで表示され、コードフェンスと見出し記号は表示されたままです。Ctrl+O でコードフェンスと言語名を含む元の Markdown をコピーできます。

## コマンド

| コマンド | 操作 |
|---|---|
| `/chat`、`/plan`、`/build` | モードを選びます。 |
| `/agent [名前]`、`/agents` | 「エージェント」で説明するとおりに、エージェントを選ぶか一覧表示します。 |
| `/new`、`/clear` | Chat で新しい会話を始めます。 |
| `/sessions`、`/resume` | スレッドセンターを開きます: Tab/Shift+Tab 絞り込み · g グループ · ↑/↓ · Enter · Esc · n 新規 · Ctrl+D ×2 削除。 |
| `/rename タイトル` | 会話の名前を変更します。 |
| `/delete confirm` | 会話を削除します。 |
| `/export ファイル` | 会話を Markdown で作業ディレクトリに保存します。既存のファイルには保存できません。 |
| `/retry`、`/regen` | 最後の回答を再生成します。 |
| `/edit テキスト` | 最後のメッセージを置き換えて再生成します。 |
| `/system テキスト` | 会話のシステムメッセージを設定します。 |
| `/compact` | 現在のモデルで古いやり取りを要約します。「速度とコンテキスト」を参照してください。 |
| `/undo` | 最後の Build のやり取りで変更されたファイルを復元し、そのやり取りを削除します。「Checkpoints」を参照してください。 |
| `/bench` | 現在のモデルの速度を測定します。「Benchmark」を参照してください。 |
| `/model`, `/gguf` | モデル選択と推論レベルのパネルを開きます。`/gguf` は GGUF ファイルだけを表示します。 |
| `/default モデル` | 既定のモデルを保存します。 |
| `/import パス` | 絶対パスで GGUF ファイルを一覧に追加します。 |
| `/forget パス` | インポートした GGUF を一覧から外します。ファイルは残ります。 |
| `/inspect パス` | GGUF ファイルのメタデータを表示します。 |
| `/storage ディレクトリ` | モデルディレクトリを変更します（絶対パス）。 |
| `/devices` | ランタイムのバージョン、llama.cpp のデバイス、メモリを表示します。 |
| `/set`、`/settings` | 推論の設定（後述）。 |
| `/permissions` | Build の権限レベルを選びます。 |
| `/cd [ディレクトリ]` | 作業ディレクトリを表示または変更します。 |
| `/workspace ディレクトリ` | プロジェクトディレクトリを新しい会話で開きます。 |
| `/read パス` | プロジェクトのファイルを表示します（最大 32 KiB）。 |

その他の入力:

- `!コマンド` は、`!pwd` のように作業ディレクトリでシェルコマンドを実行します。出力は最大 32 KiB まで、コマンドの下に折りたたんで表示され、会話に保存されて次のメッセージとともに送信されます。Esc で中断できます。Plan では使えません。
- `@path/to/file` でプロジェクトのファイルをメッセージに添付します。
- `#explorer タスク` でメッセージをエージェントに送ります。
- `$example` でスキル `.agents/skills/example/SKILL.md` を使います。候補は `AGENTS.md` とプロジェクトのスキルフォルダーから表示されます。

起動するたびに新しい会話が開きます。別のディレクトリの会話を再開するときは、Enter でそのディレクトリに切り替え、Esc で取り消します。

### Checkpoints

Ferret は Build の各やり取りの前にプロジェクトのファイルを記録し、やり取りの後にもう一度記録します。`/undo` は、チェックポイントが残っている最新のやり取りで変更されたファイルを復元し、そのやり取りと以降のメッセージを会話から削除します。`/undo` を繰り返すと、さらに 1 つ前に戻ります。やり取りの後に、たとえばエディターで変更されたファイルは残され、一覧に表示されます。Ferret は会話ごとに最新 20 個のチェックポイントを保持します。

Git リポジトリでは、チェックポイントは別のインデックスで作られた `refs/ferret/` 以下のコミットです。あなたのインデックス、ブランチ、stash は変わりません。それ以外のディレクトリでは、Ferret は `.git`、`target`、`node_modules` を除いて最大 2000 ファイル、64 MiB を `$XDG_STATE_HOME/argvus/ferret/checkpoints/` にコピーします。プロジェクト外でコマンドが変更したファイルは復元されません。

### Benchmark

`/bench` は現在のモデルに同じプロンプトを送り、温度 0、シード 1 で 128 トークンを生成して、プロンプト処理と生成の速度を表示します。各実行はモデルの起動時の設定とともに保存され、結果には同じモデルの直近 5 回の実行と速度の変化が表示されるので、`/set` の値を比較できます。

## ヘッドレスモード

`-p タスク` は、スクリプトや Makefile 向けに、インターフェースなしで 1 回のやり取りを実行します。

```bash
argvus ferret -p "コミットされていない変更をレビューして" --agent reviewer --permission read-only
git diff | argvus ferret -p - --mode plan
```

| オプション | 値 |
|---|---|
| `-p`、`--prompt` | タスク。`-` を指定すると標準入力から読み込みます。 |
| `--agent` | エージェント名。 |
| `--mode` | `chat`、`plan`、`build`。既定値: `build`。 |
| `--permission` | `ask`、`auto`、`full`、`read-only`。既定値: `ask`。 |
| `--model` | Ollama のモデル、または GGUF の絶対パス。既定値: 保存済みの既定モデル。 |
| `--workspace` | プロジェクトのディレクトリ。既定値: 現在のディレクトリ。 |

回答は標準出力に、ツール呼び出し、委任されたエージェントの手順、警告は標準エラー出力に書き出されます。呼び出しを承認できる人がいないため、確認が必要な呼び出しは拒否され、モデルにはその理由が伝えられます。タスクに必要な権限を `--permission` で選んでください。会話は保存されません。終了ステータスは、やり取りが回答で終わると 0、停止または失敗すると 1、オプションが無効かモデルがない場合は 2 です。

## 推論の設定

設定していない値には、`llama-cli` や `ollama run` と同じくモデルとランタイムの既定値が使われ、送信されません。Ferret が設定するのはコンテキストだけで、ほかの値を選ばない限り、チャットでは 4096 トークン、Plan と Build では 8192 トークンです。

### /set コマンド

```text
/set --temp=0.7 -c=4096            llama.cpp のフラグで値を設定
/set temperature=0.7 context=4096  または設定名で指定
/set reset --temp                  1 つの値を消去
/set reset all                     全体の値をすべて消去
/set                               設定画面を開く
```

各値には `=` が必要で、1 行で複数の値を設定できます。`/set` は全体の値を変更し、同等のコマンドを表示します。Ollama のモデルでは、`-c`、`-t`、`-ngl`、`-b` がそれぞれ `num_ctx`、`num_thread`、`num_gpu`、`num_batch` を設定します。`extra_args` は行の残りを受け取ります。例: `/set extra_args=--no-warmup --mlock`。

位置指定の形式 `/set Vulkan0 3 4 2048 0.7 512 0.95 40 1.1 -` は引き続き使えますが、非推奨です。

### 設定画面

`Alt+S`、`/settings`、または引数なしの `/set` で設定画面を開きます。各行には値、フラグ、設定元（モデルの既定値、Ferret の既定値、全体、このモデル）が表示されます。現在のランタイムが使わない行は淡色で表示されます。画面下部には同等のコマンドが表示されます。

| キー | 操作 |
|---|---|
| ↑ / ↓、PgUp / PgDn、Home / End | 移動 |
| Enter | 値を編集。Enter で適用、Esc で取り消し、空の値で消去 |
| ← / → | 使用できる値または検出したデバイスから選択 |
| Del、Backspace | 値を消去 |
| Tab | 全体の値と現在のモデルの値を切り替え |
| Ctrl+S | 保存 |
| Ctrl+O | 同等の `llama-server` コマンドまたは Ollama のオプションをコピー |
| Esc | 閉じる。未保存の変更がある場合、Enter で破棄し、ほかのキーで編集を続けます |

モデルの値は、そのモデルについてだけ全体の値より優先されます。GGUF モデルはパスで、Ollama モデルは名前で識別されます。

### 起動時の設定（llama.cpp）

`llama-server` のオプションです。変更すると、次のメッセージで `llama-server` が再起動します。

| 設定 | フラグ | 値 | 意味 |
|---|---|---|---|
| `device` | `--device`、`-dev` | `none` またはカンマ区切りの名前（例: `Vulkan0`） | 推論に使うデバイス。`none` は CPU だけを使います。 |
| `gpu_layers` | `-ngl`、`--gpu-layers`、`--n-gpu-layers` | 数値、`auto`、`all` | GPU に置くモデルのレイヤー。 |
| `threads` | `-t`、`--threads` | 1 以上 | 生成に使う CPU スレッド。 |
| `threads_batch` | `-tb`、`--threads-batch` | 1 以上 | プロンプトの読み取りに使う CPU スレッド。 |
| `context` | `-c`、`--ctx-size` | 256 〜 4194304 | コンテキストサイズ（トークン）。既定値: チャットは 4096、Plan と Build は 8192。 |
| `batch` | `-b`、`--batch-size` | 1 以上 | プロンプト読み取り時の論理バッチサイズ。 |
| `ubatch` | `-ub`、`--ubatch-size` | 1 以上 | 物理バッチサイズ。 |
| `flash_attn` | `-fa`、`--flash-attn` | `on`、`off`、`auto` | Flash attention。 |
| `cache_type_k` | `-ctk`、`--cache-type-k` | `f32`、`f16`、`bf16`、`f8_e4m3`、`q8_0`、`q4_0`、`q4_1`、`iq4_nl`、`q5_0`、`q5_1` | K キャッシュのデータ型。量子化した型はメモリ使用量が少なくなります。 |
| `cache_type_v` | `-ctv`、`--cache-type-v` | `cache_type_k` と同じ | V キャッシュのデータ型。 |
| `load_mode` | `-lm`、`--load-mode` | `auto`、`none`、`mmap`、`mlock`、`mmap+mlock`、`dio` | モデルファイルをメモリに読み込む方法。 |
| `extra_args` | — | `llama-server` の引数 | `llama-server` のその他のオプション。 |

### サンプリングの設定（llama.cpp と Ollama）

これらの値はリクエストごとに送信され、再起動なしで次のメッセージから反映されます。

| 設定 | フラグ | 値 | 意味 |
|---|---|---|---|
| `temperature` | `--temp`、`--temperature` | 0 〜 5 | 回答のランダムさ。小さいほど予測しやすくなります。 |
| `top_k` | `--top-k` | 0 〜 100000 | 確率の高い上位 k 個のトークンからだけ選びます。0 で無効。 |
| `top_p` | `--top-p` | 0 〜 1 | 累積確率がこの値に達するまでの上位トークンから選びます。 |
| `min_p` | `--min-p` | 0 〜 1 | 最も確率の高いトークンに対するこの割合より低いトークンを除外します。 |
| `typical_p` | `--typical`、`--typical-p` | 0 〜 1 | 局所的に典型的なサンプリング。1 で無効。 |
| `repeat_penalty` | `--repeat-penalty` | 0 〜 5 | 繰り返しトークンへのペナルティ。1 で無効。 |
| `repeat_last_n` | `--repeat-last-n` | -1 以上 | 繰り返しを確認する直近のトークン数。-1 はコンテキスト全体。 |
| `presence_penalty` | `--presence-penalty` | -2 〜 2 | すでに出現したトークンへのペナルティ。 |
| `frequency_penalty` | `--frequency-penalty` | -2 〜 2 | 出現回数に応じて大きくなるペナルティ。 |
| `seed` | `-s`、`--seed` | 0 〜 4294967295 | 乱数シード。同じシードと同じ値なら回答が再現されます。 |
| `max_tokens` | `-n`、`--n-predict`、`--predict` | 1 以上でコンテキストより小さい値 | 回答の最大長。Ollama には `num_predict` として送信されます。 |

### Ollama の設定

| 設定 | フラグ | 値 | 意味 |
|---|---|---|---|
| `num_ctx` | Ollama モデルでの `-c` | 256 〜 4194304 | コンテキストサイズ。既定値: チャットは 4096、Plan と Build は 8192。 |
| `num_gpu` | Ollama モデルでの `-ngl` | -1 以上 | GPU に置くレイヤー。 |
| `num_thread` | Ollama モデルでの `-t` | 1 以上 | CPU スレッド。 |
| `num_batch` | Ollama モデルでの `-b` | 1 以上 | プロンプト読み取り時のバッチサイズ。 |
| `keep_alive` | — | `5m`、`1h`、`0`、`-1` などの期間 | Ollama がモデルを読み込んだままにする時間。`-1` は読み込んだままにします。 |

### エージェント設定（Plan と Build）

| 設定 | フラグ | 値 | 意味 |
|---|---|---|---|
| `max_steps` | — | 1〜1024 | Plan または Build の 1 ターンでモデルが進めるステップ数。既定値: 16。 |

モデルが同じツール呼び出しを同じ引数で 3 回目に要求したときも、ターンは停止します。

### シェル設定（Build）

これらの値は全体設定です。モデルごとに上書きすることはできません。

| 設定 | フラグ | 値 | 意味 |
|---|---|---|---|
| `shell_allow` | — | カンマ区切りのコマンド（例: `cargo check, cargo test, git status, git diff`） | 確認なしでサンドボックス内で実行されるコマンド。「自動」ではネットワーク付きでも、「読み取り専用」では通常は確認されるコマンドでも実行されます。コマンドの先頭の語がエントリと一致し、`;`、`&`、`\|`、`>`、`<`、バッククォート、`$(` を含まない場合に一致します。既定では空です。 |
| `ro_binds` | — | カンマ区切りのディレクトリ（例: `~/.cargo/bin, ~/.rustup`） | サンドボックス内の同じパスに読み取り専用でマウントするディレクトリ。`~/` はホームディレクトリです。その中の `bin` ディレクトリは `PATH` の先頭に置かれます。 |

`/set` では、リストは次の設定までの語を受け取ります。例: `/set shell_allow=cargo check, cargo test`。

### Ferret が管理する引数

Ferret は常に、モデル、`--host 127.0.0.1`、空きポート、ランダムな API キー、`--offline`、`--no-webui`、`--jinja`、`--parallel 1`、`--no-context-shift` を付けて `llama-server` を起動します。`extra_args` では、サーバーをネットワークに公開するオプション、Web UI・ツール・エージェントを有効にするオプション、別のモデルを読み込むオプション（`--host`、`--port`、`--api-key`、`-m`、`-hf` など）は使えません。`-c` のように専用の設定があるオプションは、その設定名を示して拒否されます。

### 推論

| 設定 | フラグ | 値 | 意味 |
|---|---|---|---|
| `effort` | — | `off`, `on`, `low`, `medium`, `high` | Ollama と llama.cpp の推論レベル。設定の「推論」グループ、または `/set effort=high` で設定します。`reasoning` と `think` は別名として受け付けます。 |

`qwen3` などの推論モデルは、回答の前に推論過程をストリームします。Ferret はそれを淡い枠「考中…」に最後の6行まで表示します。回答が始まると枠は「思考 · N 行 · Ctrl+T」の1行にたたまれ、Ctrl+T で展開できます。推論は保存されず、モデルに送り返されることもありません。Plan と Build はステップごとに表示し、委任されたエージェントの推論は非表示のままです。Ollama モデルの応答を速くするには、`/set effort=off` または設定（Alt+S）で推論をオフにします。ヘッドレスモードでは、モデルが推論を始めると標準エラー出力に「考中…」の通知を書き出しますが、推論の内容は表示されません。

推論レベルに対応するモデルを選ぶと、「{model} の推論レベルを選択」パネルが開きます。Enter はそのレベルをモデルの既定値として全会話に保存し、現在の会話だけの選択は取り消します。`s` はそのレベルを現在の会話だけに使い、会話と一緒に保存されて再開時も保持されます。Esc はモデル一覧に戻ります。「(既定)」はモデル自身の既定値、「(現在)」は使用中のレベルを示します。推論を制御できないモデルはすぐに選択されます。レベルはモデルによって異なります。gpt-oss は低・中（既定）・高を受け付け、qwen3 などの推論モデルはオフとオン（既定はオン）を受け付けます。他のモデルには何も送信されません。受け付けないレベルは調整されます。オンはモデルの既定レベルに、gpt-oss のオフは低に（gpt-oss は推論を止められないため）、オフ/オンのモデルの任意のレベルはオンになります。適用されるのは、会話の選択、モデルの設定、全体の設定の順です。

### 速度とコンテキスト

回答のたびに、ステータス行に `llama-cli` と同じ形式の `[ Prompt: … t/s | Generation: … t/s ]` と、使用中のコンテキストが表示されます。会話がコンテキストに収まらなくなると、Ferret は古いやり取りをリクエストから外して警告を表示します。外したやり取りも保存済みの会話には残ります。回答用に `max_tokens`、またはコンテキストの 4 分の 1 を確保します。

Plan と Build では、Ferret はまず古いツール結果を、モデルに再読み込みの方法を伝える短い注記に置き換え、最新の結果はそのまま残します。それでも収まらない場合にだけやり取りを外します。コンテキストを設定していない場合、Plan と Build は 8192 トークンを使います。設定した値が 8192 トークン未満だと、Plan と Build は警告を表示します。Alt+S で設定を開いて増やせます。

`/compact` は、最後の 2 回を除くすべてのやり取りを現在のモデルに要約させます。以降のリクエストではそれらのやり取りの代わりに要約が送られ、もう一度 `/compact` を実行すると要約が拡張されます。保存された会話にはすべてのメッセージが残ります。要約済みのメッセージを編集または再生成すると、要約は削除されます。

## 権限

`/permissions` で Build にできることを選びます:

- **確認する**: ネットワークアクセスとプロジェクト外へのアクセスを確認します。コマンドはネットワークなしの Bubblewrap サンドボックスで実行されます。
- **自動**: 「確認する」と同じで、さらに `shell_allow` のコマンドをネットワーク付きで確認なしに実行します。
- **フルアクセス**: 確認なしで、あなたのアカウントで直接 Build のツールを実行します。ただし作業ディレクトリ外のファイルは除きます。
- **読み取り専用**: ファイルの変更とコマンドを確認します。コマンドからはプロジェクトが読み取り専用に見えます。`shell_allow` のコマンドは確認なしで実行されます。

ファイルの削除、変更されたファイルの上書き、作業ディレクトリ外のファイルは常に確認されます。承認時は y または F6 で許可、n で拒否してモデルが読む理由を入力（Enter で送信、F7 で理由なしに拒否）、a で別の会話を開始・開くか作業ディレクトリを変えるまで同じツールを同じ理由で許可、s でターンを停止します。サンドボックス内のホームディレクトリは `ro_binds` のディレクトリ以外は空で、Cargo は一時的な `CARGO_HOME` を使い、`/etc/ssl` と `/etc/ld.so.cache` は利用できます。編集やファイル置き換えの承認では、変更が最大 40 行の diff で表示されます。会話内のファイル編集には操作とファイルパスだけが表示され、Ctrl+T でツールの結果を確認できます。作業ディレクトリを変えると、権限は「確認する」に戻ります。

## ファイルと設定

- 会話、プロンプト履歴（直近1000件）、`/bench` の結果（SQLite）: `$XDG_DATA_HOME/argvus/ferret/history.sqlite3`（`~/.local/share/argvus/ferret/history.sqlite3`）。
- Git 以外のチェックポイント: `$XDG_STATE_HOME/argvus/ferret/checkpoints/`（`~/.local/state/argvus/ferret/checkpoints/`）。
- プロジェクトのフック: `AGENTS.md` があるプロジェクトの `.agents/hooks.json`。
- 管理対象モデル: `$XDG_DATA_HOME/argvus/ferret/models/`。
- ARGVUS の設定: `~/.config/argvus/config/extensions.json` の `ferret`:
  - `default_model`: 起動時に選択されるモデル
  - `model_directory`: モデルディレクトリ
  - `inference`: 全体の推論設定
  - `models`: モデルごとの値
  - `shell`: シェル設定の `allow` と `ro_binds`
  - `mcp`: MCP サーバー。それぞれ `command`、`args`、`env`、`enabled` を持ちます

以前のバージョンで保存した設定は、次回起動時に変換されます。以前の既定値と同じ値は削除され、モデルの既定値が使われます。`$XDG_DATA_HOME/argvus/prompt` のデータは `$XDG_DATA_HOME/argvus/ferret` に移動します。

## トラブルシューティング

- **Ferret が `argvus-ai` が必要だと表示する**: `sudo pacman -S argvus-ai` でインストールします。
- **`llama-server --list-devices` に GPU が表示されない**: `ggml-vulkan` と GPU の Vulkan ドライバーをインストールし、`vulkaninfo --summary` で確認します。
- **`llama-server` が起動しない、またはメモリが足りない**: `-ngl` やコンテキスト（`-c`）を減らすか、`-ctk=q8_0 -ctv=q8_0` を使います。`--device=none` なら CPU で動作します。
- **Ollama のモデルが一覧に表示されない**: `ollama pull` でダウンロードし、`ollama --version` で Ollama が 0.40 以降か確認します。
- **最後のメッセージがコンテキストを超えると表示される**: `-c` でコンテキストを増やすか、メッセージを短くします。
