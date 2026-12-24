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

`argvus projects` abre a lista na interface escolhida em Control Center → Aparência → Estilo de Aplicação → Interfaces das aplicações → **ARGVUS Projects** (TUI por predefinição). `--gui` e `--tui` escolhem uma interface para uma única execução. `argvus projects pick` segue a mesma preferência.

A TUI abre numa janela flutuante de 1060×700. Escrever filtra; ↑ e ↓ selecionam; Tab e Shift+Tab alternam entre a lista e os botões; ← e → deslocam-se entre os botões; Enter executa o botão em foco; Esc fecha. O clique e a roda do rato também funcionam. O painel de detalhes mostra o caminho, o ramo Git e o atalho. Os botões são **Abrir** e **Copiar caminho**.

## O que é um projeto

Um projeto é um diretório listado na configuração (`/projects/paths`), ou um subdiretório de
uma raiz listada em `/projects/roots`. No máximo nove projetos aparecem na lista: os números dos
atalhos `SUPER + CTRL + N`. Abrir um projeto foca o seu workspace do Hyprland. Na primeira vez que
um projeto é aberto, o ARGVUS inicia dentro dele um terminal e o editor definido em
`/projects/editor`.

A configuração é lida e gravada por `argvus config`, então o Control Center e o shell veem a mesma
lista.

## Workspaces de projetos e taskbar

Os workspaces de projetos abertos aparecem na fila de workspaces. O projeto ativo mostra o nome, caminho e atalho na dica. Os workspaces dos projetos inativos ficam ocultos; o ícone de mala continua a listar os projetos abertos em todos os monitores.

Passe o cursor sobre a pasta Projetos, junto a Agentes de IA em Utilitários, para ver os projetos abertos em todos os monitores. Clique num projeto para focar o respetivo espaço de trabalho.

O caminho canônico do diretório determina uma identidade estável: alterar a ordem da lista altera o atalho, mas não o workspace. Projetos com nomes de diretório iguais ficam separados; links simbólicos para o mesmo diretório são deduplicados. Terminal e editor recebem explicitamente o workspace de destino. Editores que reutilizam um processo/janela existente podem manter o comportamento de workspace do próprio aplicação.

Workspaces abertos antes da atualização mantêm suas janelas e nomes nativos. Abrir um projeto após a atualização usa sua nova identidade derivada do caminho; feche as janelas antigas quando for conveniente. Não há associação nem movimentação automática porque o nome antigo não identifica o diretório com segurança. Com nomes de diretório duplicados, use o seletor, um número ou o caminho canônico completo em vez de um nome ambíguo.

Abrir um projeto regenera atomicamente `$XDG_RUNTIME_DIR/argvus/project-workspaces.json`, usando a lista configurada e as traduções. Esse ficheiro é metadado da sessão para rótulos e tooltips; não é configuração e não deve ser editado. Reabra um projeto após alterar a lista ou o idioma para atualizar os rótulos. Atualize `argvus`, `argvus-shell` e a configuração do `argvus-shell` para usar essa integração.

## Projectos

`argvus projects list --resolved` → `argvus launcher`

O launcher principal usa Quickshell/QML com um motor local de pesquisa em Rust. Pesquisa aplicações, janelas abertas, definições, ações, projetos, hosts SSH, ficheiros e atalhos. Com a fonte ficheiros ativada, a pesquisa de ficheiros analisa automaticamente a HOME do utilizador e ignora pastas do sistema como .config e .cache. O índice fica em cache e é atualizado a pedido (ou após 15 minutos), com limites de 10.000 ficheiros e 4.000 diretórios, para que um lançador inativo não analise a HOME nem aumente a memória. Apenas nomes e caminhos são indexados, nunca o conteúdo dos documentos. Ficheiros recentes dependem do registo XDG. Ficheiros ocultos são excluídos por predefinição e ligações simbólicas de diretórios não são seguidas.

`Super + O` abre o seletor na interface escolhida (TUI por predefinição). **Pesquisar por nome ou caminho**. `↑` / `↓` · `Enter` · `Esc`
