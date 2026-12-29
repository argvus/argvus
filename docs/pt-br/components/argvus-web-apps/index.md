# ARGVUS Web Apps

Abra sites em janelas de aplicativo usando um navegador instalado. Abra
**ARGVUS Web Apps** pelo Launcher ou execute `argvus web-apps --gui`. Para a
interface de terminal, execute `argvus web-apps --tui`.

Selecione **Novo**, informe um nome e uma URL HTTP ou HTTPS e salve. Pesquise
por nome ou URL e selecione um item para abrir, editar ou remover. Na TUI, a
janela tem um campo de pesquisa, uma lista de aplicativos e um painel de
detalhes. O painel mostra nome, URL, navegador, perfil e origem do ícone, e os
botões Abrir, Novo, Editar e Remover. Tab e Shift+Tab movem o foco entre a lista
e os botões. Enter executa o botão focado; na lista, abre o aplicativo
selecionado ou cria um quando não há nenhum. Cima e Baixo selecionam um
aplicativo, e a roda do mouse rola a lista. Em um formulário, Tab, Cima e Baixo
passam pelos campos e pelos botões Salvar e Cancelar. Enter edita um campo de
texto ou passa para a próxima opção de um campo com opções. Esquerda e Direita
alteram um campo com opções. Na lista, Ctrl+N cria, Ctrl+E edita e Ctrl+Delete
remove. Em um formulário, Ctrl+S salva. Esc fecha o aplicativo ou sai do
formulário. O mouse pode clicar em linhas, campos e botões. A remoção exige
confirmação e mantém os dados do navegador por padrão. Com o navegador fechado,
uma segunda confirmação permite excluir os dados do perfil dedicado junto com o
cadastro.

Escolha GTK ou TUI em **Control Center → Aparência → Estilo dos aplicativos →
Interfaces dos aplicativos → ARGVUS Web Apps**. O Launcher e `argvus web-apps`
usam essa preferência no modo mosaico. A interface GTK abre em uma sobreposição
centralizada no Wayland quando o compositor oferece suporte a layer shell.

```sh
argvus control-center appearance web-apps
argvus web-apps list
argvus web-apps create --name Exemplo --url https://example.org
argvus web-apps edit <id> --name "Site de exemplo"
argvus web-apps launch <id>
argvus web-apps remove <id> --yes
argvus web-apps remove <id> --yes --delete-profile
```

A seleção automática usa o padrão do sistema quando compatível e busca outro
navegador instalado se necessário. Sites comuns também podem ser cadastrados, mesmo sem suporte a PWA. Os candidatos incluem Chromium, Chrome,
Brave, Edge, Vivaldi e Opera. Um navegador selecionado explicitamente precisa
estar disponível para abrir o WebApp. Use `--browser auto` para voltar à seleção
automática. A associação usa a identidade Wayland nativa de Chrome, Brave e
Chromium. Outras variantes e XWayland podem exibir o ícone genérico. Uma janela
já aberta pode manter a identidade anterior depois de mudar a URL ou navegador.

Escolha um ícone automático do próprio site, um arquivo, uma URL de imagem, um
ícone do tema ou o ícone genérico. Se a busca falhar, o modo automático usa o
genérico. Na CLI, use `--icon-file`, `--icon-url`, `--icon-theme`,
`--icon-auto` ou `--icon-generic`.

O perfil compartilhado usa sessões existentes. O perfil dedicado mantém cookies
e configurações separados. Escolha `--profile isolated` quando dois WebApps
tiverem a mesma identidade de janela. O navegador fornece o sandbox nos dois
modos.

Os metadados ficam em `$XDG_CONFIG_HOME/argvus/web-apps`. Os lançadores e ícones
ficam em `applications/` e `icons/hicolor/` sob `$XDG_DATA_HOME`. Os perfis
dedicados ficam em `$XDG_DATA_HOME/argvus/web-apps/profiles`.
