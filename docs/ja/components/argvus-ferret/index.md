# ARGVUS Ferret

ARGVUS Ferret は GGUF と Ollama のモデルを使うローカルチャットです。ランチャーと AI メニューに表示するには、オプションの `argvus-ai` をインストールします。

```bash
argvus ferret
argvus ferret --workspace /path/to/project
```

```text
/models
```

`Enter` 送信 · `Shift+Enter` 改行 · `F2` 警告 · `?` ショートカット · `← / /resume` スレッド.

起動時は新しい会話が開きます。`/sessions` で会話を再開できます。ディレクトリの変更は Enter で確定、Esc で取り消します。

- 作業ディレクトリ — `/cd ../` · `!pwd`
- 会話を削除 — `/sessions` → `Ctrl+D` → `Ctrl+D`
- 入力履歴 — `↑` / `↓`
- クリア / 終了 — `Ctrl+C` / `Ctrl+C Ctrl+C`
- `.agents/skills/example/SKILL.md` → `$example`

`/` でコマンドを絞り込み、Tab で補完できます。`!pwd` などのコマンドはローカルのシェルで実行されます。出力は最大 32 KiB まで会話に保存され、次のメッセージとともにモデルに渡されます。Esc で中断できます。

入力欄は自動で折り返し、最大 6 行まで広がります。警告の横に現在のモード (Chat、Plan、Build) が表示されます。Shift+Tab でモードを順に切り替え、`/chat`、`/plan`、`/build` で直接選べます。

`?` → `Ctrl+T` · `F3` · `PgUp` / `PgDn` · `@path/to/file` · `Alt+M` (`/models`)

画面下部のモデル一覧では、現在のモデルに点が付きます。右の列には取得できた GGUF メタデータまたは Ollama の情報が表示されます。

コマンド出力は折りたたんで表示され、Ctrl+T で展開できます。スキル候補にはプロジェクトの AGENTS.md とスキルフォルダーを使用します。

会話には整形された Markdown が表示され、対応言語のコードには構文の色分けが適用されます。コードフェンスと見出し記号は表示されたままです。`Ctrl+O` でコードフェンスと言語名を含む元の Markdown をコピーできます。

Plan ではファイルを参照できます。F6 で Build に移り、計画に従ってファイルを作成・編集します。Ctrl+T で結果を表示します。

ファイルを削除 / 変更されたファイルを上書き → `F6` 承認 · `F7` 拒否.

`/sessions` · セッション詳細 · ↑/↓ · Enter · Esc · n · Ctrl+D ×2.

`F2` — 警告. k 保持 · Esc 破棄 · Ctrl+O コピー.

`/permissions` — 権限

- **確認する** — ネットワークと外部アクセスを確認.
- **自動** — 定義済みのネットワーク照会を許可.
- **フルアクセス** — 確認なしで Build ツールを実行.
- **読み取り専用** — ファイル変更を確認.

ファイル編集時には操作とファイルパスのみが表示されます。

## セッションと設定

新しい会話は Chat で開始します。Chat は `llama-cli` や `ollama run` と同じく、メッセージと設定した値だけを送信します。ツールや Ferret からの指示は含みません。Plan はファイルを読み、Markdown で計画を提示します。Build はファイルを変更できます。会話ごとにモードが保存され、以前の会話は Chat で開きます。`/regen` で最後の回答を再生成し、`/clear` で新しい会話を始めます。

- セッション (SQLite) — `$XDG_DATA_HOME/argvus/ferret/history.sqlite3` (`~/.local/share/argvus/ferret/history.sqlite3`).
- 管理対象モデル — `$XDG_DATA_HOME/argvus/ferret/models/`.
- ARGVUS の共有設定 — `~/.config/argvus/config/extensions.json` → `ferret.default_model`, `ferret.model_directory`, `ferret.inference`, `ferret.models`.

`$XDG_DATA_HOME/argvus/prompt` → `$XDG_DATA_HOME/argvus/ferret`.

## 推論の設定

`Alt+S`、`/settings`、または引数なしの `/set` で設定画面を開きます。設定していない値には、`llama-cli` や `ollama run` と同じくモデルとランタイムの既定値が使われます。Ferret が設定するのはコンテキストだけで、既定値は 4096 トークンです。

- `/set -c=2048 -t=4 -ngl=4 --temp=0.7` のように、llama.cpp のフラグまたは `context=2048` のような長い名前で値を設定します。`/set reset --temp` と `/set reset all` で消去します。Ollama のモデルでは、`-c`、`-t`、`-ngl` がそれぞれ `num_ctx`、`num_thread`、`num_gpu` を設定します。
- 画面には各値とそのフラグ、設定元が表示されます。`Tab` で全体の値と現在のモデルの値を切り替えます。`Ctrl+S` で保存し、`Ctrl+O` で同等の `llama-server` コマンドまたは Ollama のオプションをコピーします。
- 起動時の値を変更すると、次のメッセージで `llama-server` が再起動します。`extra_args` で `llama-server` の他のフラグを渡せます。ただし、ネットワークを開くフラグやモデルを置き換えるフラグは使えません。
- 回答ごとに、ステータス行に `[ Prompt: … t/s | Generation: … t/s ]` と使用中のコンテキストが表示されます。
- 位置指定の形式 `/set Vulkan0 3 4 2048 0.7 512 0.95 40 1.1 -` は引き続き使えますが、非推奨です。保存済みの設定は次回起動時に変換され、既定値は送信されなくなります。
