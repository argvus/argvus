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

入力欄は自動で折り返し、最大 6 行まで広がります。計画中は警告の横に Plan mode と表示されます。Shift+Tab でモードを切り替えます。

`?` → `Ctrl+T` · `F3` · `PgUp` / `PgDn` · `@path/to/file` · `Alt+M` (`/models`)

画面下部のモデル一覧では、現在のモデルに点が付きます。右の列には取得できた GGUF メタデータまたは Ollama の情報が表示されます。

コマンド出力は折りたたんで表示され、Ctrl+T で展開できます。スキル候補にはプロジェクトの AGENTS.md とスキルフォルダーを使用します。

会話には整形された Markdown が表示され、対応言語のコードには構文の色分けが適用されます。`Ctrl+O` でコードフェンスと言語名を含む元の Markdown をコピーできます。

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

新しいセッションは Build で開始します。Plan はファイルを読み、Markdown で計画を提示します。

- セッション (SQLite) — `$XDG_DATA_HOME/argvus/ferret/history.sqlite3` (`~/.local/share/argvus/ferret/history.sqlite3`).
- 管理対象モデル — `$XDG_DATA_HOME/argvus/ferret/models/`.
- ARGVUS の共有設定 — `~/.config/argvus/config/extensions.json` → `ferret.default_model`, `ferret.model_directory`, `ferret.inference`.

`$XDG_DATA_HOME/argvus/prompt` → `$XDG_DATA_HOME/argvus/ferret`.
