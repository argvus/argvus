# ARGVUS Web Apps

ランチャーから Web Apps を開くか、以下のコマンドを使います。名前と HTTP または HTTPS の URL を入力して保存します。登録したアプリは検索、起動、編集、削除できます。

次のコマンドでコントロールセンターを開き、Web Apps のインターフェースを GTK または TUI に設定できます。

```sh
argvus control-center appearance web-apps
argvus web-apps --gui
argvus web-apps --tui
argvus web-apps list
argvus web-apps create --name Example --url https://example.org
argvus web-apps edit <id> --profile isolated
argvus web-apps launch <id>
argvus web-apps remove <id> --yes
```

TUI では、ウィンドウに検索欄、Web Apps の一覧、詳細パネルがあります。詳細パネルには名前、URL、ブラウザー、プロファイル、アイコンの取得元が表示され、ボタンは「開く」「新規」「編集」「削除」です。Tab と Shift+Tab で一覧とボタンの間のフォーカスを移動します。Enter はフォーカスされたボタンを実行します。一覧では Enter で選択中の Web App を開き、Web App が無い場合は新規作成します。上下キーで Web App を選択でき、マウスホイールで一覧をスクロールできます。フォームでは Tab と上下キーで項目と「保存」「キャンセル」を移動します。Enter はテキスト項目を編集し、選択肢のある項目では次の選択肢に切り替えます。左右キーは選択肢のある項目を切り替えます。一覧では Ctrl+N で新規作成、Ctrl+E で編集、Ctrl+Delete で削除します。フォームでは Ctrl+S で保存します。Esc はアプリケーションを閉じるか、フォームを抜けます。マウスで行、項目、ボタンをクリックできます。

自動選択では、対応する既定のブラウザーを優先し、必要に応じて別のインストール済みブラウザーを使います。アイコンはサイト、ファイル、画像 URL、テーマから選べます。共有プロファイルは既存のセッションを使い、分離プロファイルは Cookie と設定を分けます。プロファイルのデータ削除には別の確認が必要です。

[English reference](../../../en/components/argvus-web-apps/index.md)
