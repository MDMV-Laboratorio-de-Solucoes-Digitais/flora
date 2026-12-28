# Validate — 229-factory-jobs-screen (R4)

- **Data:** 2026-12-28
- **Status:** APROVADO
- **Spec:** `specs/229-factory-jobs-screen/spec.md` · **Plan:** `plan.md` ·
  **Tasks:** `tasks.md` · **Analyze:** `analyze.md` (READY)
- **Roteiro:** `.specify/validations/229-factory-jobs-screen/test-roadmap.md`
- **Evidência:** `.specify/validations/229-factory-jobs-screen/evidence.md`

## Critérios verificados

| Critério | Evidência | Resultado |
|---|---|---|
| Rota server-side sem token no cliente; authz 401/403/200/timeout/erro | `factory-jobs-server.test.ts` 9 casos + spinner/log sanitizado | PASS |
| Contrato `factory-jobs/1` estrito e redação de campos desconhecidos/sensíveis | `factory-jobs-types.test.ts` (5 itens; `last_error`/`notes` descartados) | PASS |
| Quatro filas, ordenação risco→idade→id, desconhecido/stale nunca verde | `factory-jobs-utilities.test.ts` + SSR `JobsTable/JobsBoard` | PASS |
| Checklist do ESTADO FINAL ACEITÁVEL, `pass|fail|unknown|na`, âncora e `N/A` exato; `na` só em mídia/identidade | `ApprovalChecklist` + testes SSR (4 arquivos/25 testes factory) | PASS |
| Tabela padrão + quadro WIP, URL state de filtros/visão/ página/item | `parseFactoryView`/`serializeFactoryView` + E2E `?view=board` | PASS |
| Prévia de mídia acessível (Escape, foco/toque, alt/legenda) | `MediaPreview.svelte.spec.ts` browser PASS + E2E diálogo | PASS |
| WCAG 2.2 AA light/dark | axe sem achados em tabela/quadro/diálogo/dark | PASS |
| i18n pt-BR, sidebar org:admin, sem `any`/console | `svelte-check` 0 erros; eslint/prettier PASS | PASS |
| Determinismo de testes (mocks, relógio de `generated_at`, sem rede real) | suíte server 38 arquivos/201 testes PASS | PASS |

## Condições do decision R1

- NC-3: autorização server-side explícita via `/api/v1/roles/me`, exigindo `org:admin`/`*`;
  `factory:read` granular documentado como follow-up (sem mudança Rust) — atendido.
- Caminho de dados no contrato `factory-jobs/1` via rota SvelteKit server-side; sem browser→hub,
  sem SQLite/import cruzado — atendido.
- Derivação/filas/checklist em fixtures determinísticos — atendido.
- Formatos mínimos e mídia acessível — atendido.
- Sem segredo/nota/`last_error` no cliente/log — atendido.

## Lacunas e decisão

`[NV]` integração real com o hub e CI remoto no head ainda não observado na abertura deste
arquivo; o job `ci-gate`/`rust-gate` é o gate final antes do merge em `dev`. O E2E de UI
intercepta a rota no browser com fixture; o proxy real é coberto pelos testes unitários
`factory-jobs-server.test.ts` (inclui timeout de corpo lento). **R4 APROVADO** para
prosseguir ao release documental e PR.
