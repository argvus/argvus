# ARGVUS Web Apps

Abra o Web Apps no lançador ou com um dos comandos abaixo. Introduza um nome e um URL HTTP ou HTTPS e guarde. Pode pesquisar, abrir, editar ou remover as aplicações registadas.

Escolha GTK ou TUI para Web Apps no Centro de Controlo com o comando abaixo.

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

Na TUI, a janela tem um campo de pesquisa, uma lista de aplicações e um painel de detalhes. O painel mostra o nome, o URL, o navegador, o perfil e a origem do ícone. Os seus botões são Abrir, Novo, Editar e Remover. Tab e Shift+Tab movem o foco entre a lista e os botões. Enter executa o botão em foco; na lista, abre a aplicação selecionada ou cria uma se não existir nenhuma. Cima e Baixo selecionam uma aplicação, e a roda do rato percorre a lista. Num formulário, Tab, Cima e Baixo percorrem os campos e os botões Guardar e Cancelar. Enter edita um campo de texto ou passa à opção seguinte de um campo com opções. Esquerda e Direita alteram um campo com opções. Na lista, Ctrl+N cria, Ctrl+E edita e Ctrl+Delete remove. Num formulário, Ctrl+S guarda. Esc fecha a aplicação ou sai do formulário. O rato pode clicar em linhas, campos e botões.

A escolha automática usa primeiro o navegador predefinido compatível e procura outro instalado se necessário. O ícone pode vir do site, de um ficheiro, de um URL de imagem ou do tema. O perfil partilhado reutiliza a sessão existente. O perfil isolado separa cookies e definições. A eliminação dos seus dados requer uma confirmação adicional.

[English reference](../../../en/components/argvus-web-apps/index.md)
