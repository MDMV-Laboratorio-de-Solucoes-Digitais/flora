# Test — tasks-page-layout

- Regressão automatizada: `apps/frontend/tests/e2e/tasks-layout.e2e.ts` (catch-all de API mockada no browser + `StubWebSocket`, sem consumir rate limit):
  - 1400×900: 3 `[role="region"]` dentro da bounding box de `#task-board`; `board.scrollWidth <= board.clientWidth + 1`; cada coluna ≥ 240px; `document.scrollWidth <= clientWidth + 1`; `task-create-panel.bottom <= task-board-panel.top`.
  - 900×700: documento sem overflow horizontal; `board.scrollWidth >= board.clientWidth` (scroll interno permitido).
  - captura real `01-tasks-antes.png` (dev antes do fix) e `02-tasks-depois.png` (fix).
- Rodar também: axe WCAG 2.2 AA na página (sem achados), `svelte-check`, `eslint`/`prettier` nos arquivos alterados, `npm run build`, unit server completo, e `seed-flow.e2e.ts`/suíte E2E para regressão funcional (CI `e2e-browser`).
- Evidência em `.specify/validations/tasks-page-layout/{test-roadmap,evidence,validate}.md`.
