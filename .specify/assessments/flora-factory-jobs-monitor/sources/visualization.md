# Source — eixo `visualization`

- **Data**: 2026-12-19
- **Responsável**: subagente general (pesquisa web)
- **Pergunta decisória**: que formatos exibem filas de jobs de fábrica com eficácia e como permitir troca fácil entre eles.
- **Destino das NC**: NC-2 (filas), avaliação da prévia em hover.

## Recomendações práticas

1. **Tabela densa como padrão de triagem.** Cobre as quatro tarefas centrais (achar
   por critério, comparar, editar uma linha, agir sobre registros) e é a forma mais
   eficiente em espaço; fixe cabeçalho, ordenação e filtros [1].
2. **Kanban para fluxo, com swimlanes quando o dono importa.** Colunas por status e
   limites de WIP expõem gargalos; swimlanes separam stream, dono, repo ou área.
   Sem limite, a coluna vira depósito [2][3].
3. **Timeline/Gantt/roadmap só em outro zoom.** Serve para prazo, janela e
   dependência; fica sobrecarregado com centenas de tarefas e exige manutenção
   constante [4][5].
4. **DAG como modo de investigação.** Responde "o que depende do quê" e mostra
   caminhos transitivos; num pipeline denso vira emaranhado, então filtre por
   job/caminho crítico e destaque um nó [6].
5. **Cards para navegar; matriz para achar acúmulo.** Card agrupa conteúdo
   heterogêneo e leva ao detalhe, mas é menos escaneável que lista para procurar e
   comparar. A matriz status × dono/repo é uma tabela: boa para padrões, ruim em
   tela pequena [1][7][19].
6. **View switcher em abas in-page, poucas, com estado por view.** Abas funcionam
   para poucos agrupamentos; cada view deve guardar layout e filtros, e a escolha
   deve ir para a URL. O GitHub define um layout por view [4][8].
7. **Hover preview: tooltip só para microcopy; mídia grande em popover/diálogo.**
   Tooltip não serve para informação essencial e depende de mouse/teclado.
   Conteúdo com elementos focáveis pede popover/diálogo não modal: dismissível
   (Escape), hoverable e persistente, com alternativa de toque [9][10][11].
8. **Tempo real: SSE por padrão; WebSocket se o cliente também envia.** SSE é
   unidirecional e reconecta sozinho; WebSocket é bidirecional e evita poll;
   polling tem overhead HTTP. Anuncie mudanças (status message) e ofereça
   pausa/controle de frequência [12][13][14][15][16].
9. **Estados vazios e de erro específicos.** Diferencie primeiro uso, "filtro sem
   resultado" e falha; diga por que não há dados e qual a próxima ação, sem beco
   sem saída [17].
10. **Acessibilidade é requisito do formato.** Status nunca só por cor; tabela com
    `th`/escopo e rolagem própria; alvos ≥24×24 px; tooltip acionável por foco de
    teclado [10][11][18][19][20][21].

## Armadilhas/antipadrões

- Tooltip com mídia ou dado essencial: some no toque e não recebe foco [9][10].
- Hover-only: falha 1.4.13 e não existe em touch [9][11].
- Auto-refresh sem pausa nem anúncio: distrai e passa despercebido [15][16].
- Gantt com centenas de itens e requisitos voláteis [5].
- Cards para busca/comparação em vez de browsing [7].
- Cor como único status em colunas, matriz e DAG [18].
- `overflow:hidden` na tabela no mobile: o conteúdo é cortado [19].
- Misturar abas de navegação e in-page no mesmo controle [8].
- Kanban sem WIP: cada coluna vira depósito [2].

## Fontes (acesso em 2026-12-19)

- [1] NN/g, "Data Tables: Four Major User Tasks" — https://www.nngroup.com/articles/data-tables/
- [2] Atlassian, "Kanban boards" — https://www.atlassian.com/agile/kanban/boards
- [3] Atlassian, "Configure swimlanes" — https://support.atlassian.com/jira-software-cloud/docs/configure-swimlanes/
- [4] GitHub Docs, "Changing the layout of a view" — https://docs.github.com/en/issues/planning-and-tracking-with-projects/customizing-views-in-your-project/changing-the-layout-of-a-view
- [5] Atlassian, "Gantt charts" — https://www.atlassian.com/agile/project-management/gantt-chart
- [6] GitHub Docs, "Dependency graph" — https://docs.github.com/en/code-security/concepts/supply-chain-security/dependency-graph
- [7] NN/g, "Cards: UI-Component Definition" — https://www.nngroup.com/articles/cards-component/
- [8] NN/g, "Tabs, Used Right" — https://www.nngroup.com/articles/tabs-used-right/
- [9] NN/g, "Tooltip Guidelines" — https://www.nngroup.com/articles/tooltip-guidelines/
- [10] W3C APG, "Tooltip Pattern" — https://www.w3.org/WAI/ARIA/apg/patterns/tooltip/
- [11] W3C, "Understanding SC 1.4.13: Content on Hover or Focus" — https://www.w3.org/WAI/WCAG22/Understanding/content-on-hover-or-focus.html
- [12] MDN, "Using server-sent events" — https://developer.mozilla.org/en-US/docs/Web/API/Server-sent_events/Using_server-sent_events
- [13] web.dev, "Stream updates with server-sent events" — https://web.dev/articles/eventsource-basics
- [14] MDN, "WebSocket API" — https://developer.mozilla.org/en-US/docs/Web/API/WebSockets_API
- [15] W3C, "Understanding SC 4.1.3: Status Messages" — https://www.w3.org/WAI/WCAG22/Understanding/status-messages.html
- [16] W3C, "Understanding SC 2.2.2: Pause, Stop, Hide" — https://www.w3.org/WAI/WCAG22/Understanding/pause-stop-hide.html
- [17] Carbon Design System, "Empty states" — https://www.carbondesignsystem.com/building-blocks/core/patterns/empty-states
- [18] W3C, "Understanding SC 1.4.1: Use of Color" — https://www.w3.org/WAI/WCAG22/Understanding/use-of-color.html
- [19] W3C WAI, "Tables Tutorial" — https://www.w3.org/WAI/tutorials/tables/
- [20] W3C, "Understanding SC 2.5.8: Target Size (Minimum)" — https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum.html
- [21] W3C, "Understanding SC 1.4.10: Reflow" — https://www.w3.org/WAI/WCAG22/Understanding/reflow.html

`[NV]`: escala de cada formato com os dados reais da fábrica não foi testada empiricamente; as afirmações de escala vêm das fontes citadas, não de teste próprio.
