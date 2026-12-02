# ARGVUS Web Apps

ランチャーから Web Apps を開くか、以下のコマンドを使います。名前と HTTP または HTTPS の URL を入力して保存します。登録したアプリは検索、起動、編集、削除できます。

次のコマンドでコントロールセンターを開き、Web Apps のインターフェースを GTK または TUI に設定できます。

```sh
argvus control-center appearance web-apps
argvus web-apps --gtk
argvus web-apps --tui
argvus web-apps list
argvus web-apps create --name Example --url https://example.org
argvus web-apps edit <id> --profile isolated
argvus web-apps launch <id>
argvus web-apps remove <id> --yes
```

自動選択では、対応する既定のブラウザーを優先し、必要に応じて別のインストール済みブラウザーを使います。アイコンはサイト、ファイル、画像 URL、テーマから選べます。共有プロファイルは既存のセッションを使い、分離プロファイルは Cookie と設定を分けます。プロファイルのデータ削除には別の確認が必要です。

[English reference](../../../en/components/argvus-web-apps/index.md)
