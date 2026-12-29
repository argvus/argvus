# ARGVUS Web Apps

从启动器打开 Web Apps，或运行下方命令。输入名称和 HTTP 或 HTTPS 地址后保存。已添加的应用可以搜索、启动、编辑和移除。

使用以下命令在控制中心为 Web Apps 选择 GTK 或 TUI。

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

在 TUI 中，窗口包含搜索框、Web Apps 列表和详情面板。详情面板显示名称、URL、浏览器、配置文件和图标来源，并提供“打开”“新建”“编辑”“移除”按钮。Tab 和 Shift+Tab 在列表与按钮之间切换焦点。Enter 执行当前焦点按钮；在列表中，Enter 打开选中的 Web App，没有 Web App 时则新建一个。上下方向键选择 Web App，鼠标滚轮滚动列表。表单中，Tab 和上下方向键在字段及“保存”“取消”按钮间移动。Enter 编辑文本字段，或切换到有选项字段的下一个选项。左右方向键切换有选项的字段。列表中，Ctrl+N 新建，Ctrl+E 编辑，Ctrl+Delete 移除；表单中，Ctrl+S 保存。Esc 关闭应用或退出表单。鼠标可点击行、字段和按钮。

自动模式优先使用兼容的默认浏览器，有需要时使用其他已安装浏览器。图标可来自网站、本地文件、图片 URL 或系统主题。共享配置文件沿用现有会话，独立配置文件分开保存 Cookie 和设置。删除独立配置文件的数据需要单独确认。

[English reference](../../../en/components/argvus-web-apps/index.md)
