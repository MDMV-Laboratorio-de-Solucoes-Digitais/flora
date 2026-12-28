# Validate — tasks-page-layout (R4)

- **Data:** 2026-12-28 · **Status:** APROVADO
- **Bug:** `.specify/bugs/tasks-page-layout/{assessment,fix,test}.md`
- **Roteiro/evidência:** `.specify/validations/tasks-page-layout/{test-roadmap,evidence}.md`

| Critério | Evidência | Resultado |
|---|---|---|
| Reprodução do bug antes do fix | E2E pré-fix em `adadb4b16`: `boardScrollWidth` 1008 vs `boardClientWidth=506` (limite 507); `01-tasks-antes.png` | PASS (RED reproduzido) |
| 3 colunas visíveis e dentro do quadro em 1400×900 | E2E pós-fix: colunas dentro de `#task-board`, `scrollWidth <= clientWidth+1`, largura ≥240; `02-tasks-depois.png` | PASS |
| Criação acima do quadro e sem overflow da página | `task-create-panel.bottom <= task-board-panel.top`; `document.scrollWidth <= clientWidth+1` em 1400 e 900 | PASS |
| Preservação de comportamento/ids/permissões | Markup mantém ids/labels/handlers/permissões; `npm run build`, server 203 testes, teste E2E cobre página real | PASS |
| Acessibilidade WCAG 2.2 AA | axe: `sem achados` em `/tasks (layout)` | PASS |
| Qualidade estática | svelte-check 0 erros (1 warning legado), eslint/prettier rc 0 | PASS |
| Sem change de contrato/backend | diff líquido somente `+page.svelte`, `KanbanBoard.svelte`, E2E e docs/mídia | PASS |

**R4 APROVADO** para release documental e PR em `dev`; lacuna `[NV]`: CI/ACR remotos no head exato e suíte E2E completa no CI.
