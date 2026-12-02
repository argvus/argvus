# ARGVUS Web Apps

Abra o Web Apps no lançador ou com um dos comandos abaixo. Introduza um nome e um URL HTTP ou HTTPS e guarde. Pode pesquisar, abrir, editar ou remover as aplicações registadas.

Escolha GTK ou TUI para Web Apps no Centro de Controlo com o comando abaixo.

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

A escolha automática usa primeiro o navegador predefinido compatível e procura outro instalado se necessário. O ícone pode vir do site, de um ficheiro, de um URL de imagem ou do tema. O perfil partilhado reutiliza a sessão existente. O perfil isolado separa cookies e definições. A eliminação dos seus dados requer uma confirmação adicional.

[English reference](../../../en/components/argvus-web-apps/index.md)
