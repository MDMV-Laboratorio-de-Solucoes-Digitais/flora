# Validate: 228 — Settings: criar organização e workspace com retorno real

**Status: APROVADO** (2026-12-16, worktree `settings-create-fix`, branch `feature/228-settings-create-org-workspace`, base `github/dev@6e50a631e`)

## Roteiro executado (passo → comando → saída → resultado)

| # | Passo | Comando | Saída observada | Resultado |
|---|---|---|---|---|
| 1 | Tipos/templates | `bun run check` (apps/frontend) | 0 errors, 0 warnings | PASS |
| 2 | Formatação+lint | `bun run lint` | prettier OK + eslint OK (6 lints corrigidos: nome booleano, querySelector, replaceAll) | PASS |
| 3 | Specs novos (browser headless) | `bun run test:unit -- --run --project client "…/OrganizationManager.svelte.spec.ts" "…/WorkspaceCreate.svelte.spec.ts"` | 2 files, 7 passed (r1 ACR: +asserção de limpeza de campos, +botão desabilitado com slug vazio) | PASS |
| 4 | Suíte required | `bun run test:unit -- --run --project server` | 34 files, 176 passed | PASS |
| 5 | Oráculo de gate | `python3 scripts/ci/check_gate_integrity.py` | PASS, 15 floors/172 | PASS |

## Cobertura FR

- FR-001/002: teste "deriva o slug do nome, envia {name, slug}…" (payload exato asserido).
- FR-003: testes de 422 (organização) e 403 (workspace) com mensagem traduzida.
- FR-004: sucesso mostrado nos dois formulários, campos limpos.
- FR-005: guarda `isSubmitting` mantida nos handlers.
- FR-006: 7 cenários de teste novos.

## [NV] / nota de honestidade

- Os checks remotos do PR (CI no head exato) e o merge em `dev` são registrados na página do PR, não neste arquivo; este validate foi produzido antes deles.
- Verificação em staging do operador (SC-003) segue pós-deploy `[NV]`.
- Captura antes/depois de UI: **entregue** em Chromium headless (vitest browser) para os estados de erro (antes×depois) e de sucesso (depois) dos dois formulários, em `screenshots/` (6 PNGs). Captura da **tela inteira** em staging segue `[NV]` (sem sessão de navegador autorizada para o agente).
- NC-1 (causa real da falha do workspace no ambiente) permanece `[NV]`; o comportamento exigido (erro visível) está coberto por teste.

## Approvação

APROVADO para release.
