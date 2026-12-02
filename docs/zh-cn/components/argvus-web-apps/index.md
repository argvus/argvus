# ARGVUS Web Apps

从启动器打开 Web Apps，或运行下方命令。输入名称和 HTTP 或 HTTPS 地址后保存。已添加的应用可以搜索、启动、编辑和移除。

使用以下命令在控制中心为 Web Apps 选择 GTK 或 TUI。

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

自动模式优先使用兼容的默认浏览器，有需要时使用其他已安装浏览器。图标可来自网站、本地文件、图片 URL 或系统主题。共享配置文件沿用现有会话，独立配置文件分开保存 Cookie 和设置。删除独立配置文件的数据需要单独确认。

[English reference](../../../en/components/argvus-web-apps/index.md)
