# Converge — 229-factory-jobs-screen (append-only)

> Append-only: correções são registros novos; nada é renumerado, apagado ou reordenado.

## 2026-12-20 — specify/plan/tasks/analyze

- Assessment herdado da 202 (`flora-factory-jobs-monitor`, `Veredito: go` conditional) copiado como evidência; decisão do operador nesta sessão: acesso SWE-only no v1 e seguir com a tela Flora.
- `spec.md` com 5 histórias, 13 FR, entidades e critérios; `plan.md` com rota server-side, authz, fases e riscos; `checklists/requirements.md`; `tasks.md` T001–T017 (TDD); `analyze.md` **READY**, 0 bloqueantes.
- Nenhum código de produto alterado nesta fase.

## 2026-12-28 — implementação, testes, mídia e validação

- Implementadas T001–T013: parser/contrato `factory-jobs/1` + fixtures `ok/stale/error`; spike de authz em `docs/research/factory-jobs-authz.md`; rota `+server.ts` com authz via `/api/v1/roles/me` (`org:admin` ou `*`), timeout e erros sanitizados; cliente same-origin; página `(app)/factory` com tabela/quadro/URL state/refresh/estados; `JobsFilters`, `ApprovalChecklist`, `JobsBoard`, `JobsTable`, `MediaPreview`; i18n pt-BR e sidebar condicional.
- T003/T006 resolvidos sem mudança Rust: mapa de permissões existente `org:admin`/`*` em `src/lib/utils/permissions.ts`; `factory:read` granular registrado como follow-up de produto/RBAC.
- Evidências: 4 arquivos/22 testes factory server; suíte server completa 38/198; `MediaPreview.svelte.spec.ts` browser PASS; `bun run check` 0 erros; `bun run lint` e `bun run build` PASS; E2E `factory-jobs-a11y.e2e.ts` 1 passed com axe sem achados em tabela/quadro/dark; capturas reais 1400×900 em `screenshots/` (antes/depois + tabela + quadro + mídia).
- Desvios/limites: hub real permanece `[NV]` (fixtures do contrato); `bun run test:e2e` padrão depende do `globalSetup` de mint, bloqueado localmente por lock de outro projeto — mesmo spec executado com API/web reais já iniciados e storageState equivalente; `e2e-browser` do CI é advisory.
- Validação documental: test-roadmap executado, `validate.md` R4 aprovado, `release.md` R7, kit de mídia MDMV (`docs/media/229-factory-jobs-screen/`) e PR para `dev` com ACR independente/CI remoto antes do merge.


## 2026-12-28 — rodada ACR (advisory) e endurecimento

- ACR independente r1: 4 medium + lows; aplicados: chave única de mídia + URL segura no parser; timeout do proxy agora cobre corpo lento e propaga `request.signal` (inclusive já abortado) com teste; checklist `na` restrito a `media`/`mdmv-identity`; E2E explicita que `/api/factory-jobs` é fixture no browser (proxy real coberto por unitários) e audita axe com diálogo aberto; `errors[].message` genérica; timestamp inválido vira desconhecido; API_URL vazio usa fallback.
- Evidência atualizada: 4 arquivos/25 testes factory server, suíte server 38/201, client MediaPreview 1/1, E2E 1 passed com 4 auditorias axe sem achados (tabela/quadro/diálogo/dark), check/lint/build PASS.
- Lows registrados como follow-up: strings de idade em i18n, listeners/foco refinados do MediaPreview, `project_logo` do kit, `generated_at` parseável; sem blockers.
