---
title: Projetos
description: O seletor de projetos e a configuração de projetos, pelo argvus projects.
---

`argvus projects` lista e abre os seus projetos. É um comando em processo do pacote `argvus`, e
`SUPER + O` abre o seletor.

## Comandos

```text
argvus projects [--gui|--tui]      escolhe um projeto (SUPER + O), na interface escolhida
argvus projects open SELETOR       abre um projeto pela posição ou pelo nome
argvus projects add [--root] DIR   adiciona um projeto, ou uma raiz que contém projetos
argvus projects remove DIR         remove um projeto ou uma raiz
argvus projects list               mostra as raízes e os caminhos configurados
argvus projects pick [PROMPT]      mostra o caminho escolhido na lista, para outras ferramentas
```

## Interface

`argvus projects` abre a lista na interface escolhida em Control Center → Aparência → Estilo dos aplicativos → Interfaces dos aplicativos → **ARGVUS Projects** (TUI por padrão). `--gui` e `--tui` escolhem uma interface para uma única execução. `argvus projects pick` segue a mesma preferência.

A TUI abre em uma janela flutuante de 1060×700. Digitar filtra; ↑ e ↓ selecionam; Tab e Shift+Tab alternam entre a lista e os botões; ← e → movem entre os botões; Enter executa o botão em foco; Esc fecha. Clique e rolagem do mouse também funcionam. O painel de detalhes mostra o caminho, o branch Git e o atalho. Os botões são **Abrir** e **Copiar caminho**.

## O que é um projeto

Um projeto é um diretório listado na configuração (`/projects/paths`), ou um subdiretório de
uma raiz listada em `/projects/roots`. No máximo nove projetos aparecem na lista: os números dos
atalhos `SUPER + CTRL + N`. Abrir um projeto foca o seu workspace do Hyprland. Na primeira vez que
um projeto é aberto, o ARGVUS inicia dentro dele um terminal e o editor definido em
`/projects/editor`.

A configuração é lida e gravada por `argvus config`, então o Control Center e o shell veem a mesma
lista.

## Workspaces de projetos e taskbar

Workspaces de projetos abertos aparecem na fileira de workspaces. O projeto ativo mostra seu rótulo amigável, caminho e atalho no tooltip. Workspaces de projetos inativos ficam ocultos; o ícone de maleta continua listando os projetos abertos em todos os monitores.

Passe o mouse sobre a pasta Projetos, ao lado de Agentes de IA em Utilidades, para ver os projetos abertos em todos os monitores. Clique em um projeto para focar seu workspace.

O caminho canônico do diretório determina uma identidade estável: alterar a ordem da lista altera o atalho, mas não o workspace. Projetos com nomes de diretório iguais ficam separados; links simbólicos para o mesmo diretório são deduplicados. Terminal e editor recebem explicitamente o workspace de destino. Editores que reutilizam um processo/janela existente podem manter o comportamento de workspace do próprio aplicativo.

Workspaces abertos antes da atualização mantêm suas janelas e nomes nativos. Abrir um projeto após a atualização usa sua nova identidade derivada do caminho; feche as janelas antigas quando for conveniente. Não há associação nem movimentação automática porque o nome antigo não identifica o diretório com segurança. Com nomes de diretório duplicados, use o seletor, um número ou o caminho canônico completo em vez de um nome ambíguo.

Abrir um projeto regenera atomicamente `$XDG_RUNTIME_DIR/argvus/project-workspaces.json`, usando a lista configurada e as traduções. Esse arquivo é metadado da sessão para rótulos e tooltips; não é configuração e não deve ser editado. Reabra um projeto após alterar a lista ou o idioma para atualizar os rótulos. Atualize `argvus`, `argvus-shell` e a configuração do `argvus-shell` para usar essa integração.

## Projetos

`argvus projects list --resolved` → `argvus launcher`

O launcher principal usa Quickshell/QML com um motor local de busca em Rust. Pesquisa aplicativos, janelas abertas, configurações, ações, projetos, hosts SSH, arquivos e atalhos. Com a fonte arquivos habilitada, a busca de arquivos varre automaticamente a HOME do usuário e ignora pastas do sistema como .config e .cache. O índice fica em cache e é atualizado sob demanda (ou após 15 minutos), com limites de 10.000 arquivos e 4.000 diretórios, para que um lançador ocioso não varra a HOME nem aumente o uso de memória. Somente nomes e caminhos são indexados, nunca o conteúdo dos documentos. Arquivos recentes dependem do registro XDG. Arquivos ocultos são excluídos por padrão e links simbólicos de diretórios não são seguidos.

`Super + O` abre o seletor na interface escolhida (TUI por padrão). **Buscar por nome ou caminho**. `↑` / `↓` · `Enter` · `Esc`
