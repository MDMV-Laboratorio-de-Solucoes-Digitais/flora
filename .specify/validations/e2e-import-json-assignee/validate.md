# Validate — e2e-import-json-assignee (R4)

- **Data:** 2026-12-29 · **Status:** APROVADO
- **Fluxo R5:** `.specify/bugs/e2e-import-json-assignee/{assessment,fix,test}.md`
- **Roteiro/evidência:** `.specify/validations/e2e-import-json-assignee/{test-roadmap,evidence}.md`

| Critério | Evidência | Resultado |
|---|---|---|
| Causa raiz reproduzida com prova | Snapshot do artefato Playwright do CI: alerta 429 + toast de sucesso + quadro stale; falha idêntica em 3 jobs (2 runs de #996 e 1 do PR #1002) | PASS |
| Correção estabiliza o teste sob o limiter | Teste 15 passou nas 2 execuções locais da suíte completa após o helper; arquivo isolado 4 passed (32,7 s) | PASS |
| Asserções preservadas (sem afrouxar) | Diff +22/−3 apenas adiciona helper e troca 3 chamadas de visibilidade; toast, SQL de assignee e `<null>` intactos | PASS |
| Escopo mínimo | Nenhum arquivo de `src/`, backend, schema, workflow, floor ou dependência alterado | PASS |
| Lint/check local | prettier ok; eslint do arquivo rc 0; `bun run check` 0 erros (1 warning legado) | PASS |
| Gates/CI remoto, ACR e merge | `ci-gate`/`rust-gate`/`e2e-browser` no head exato, ACR independente e merge em `dev` observados após o PR | `[NV]` neste arquivo — registrados no PR/ledger/relatório |

**R4 APROVADO** para PR em `dev` (correção test-only; release documental em `.specify/releases/e2e-import-json-assignee/release.md`). Limites: CI remoto/ACR/merge/promoção `#996` são observados ao vivo após abrir o PR; `build-and-push` (webhook Coolify) permanece falha pré-existente Tier 4/SE fora do escopo.
