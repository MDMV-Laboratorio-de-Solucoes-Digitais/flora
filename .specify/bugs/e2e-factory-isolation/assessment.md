# Assessment — e2e-factory-isolation

## Sintoma observado `[EV]`

No PR #997 (spec 230), o job advisory `e2e-browser` do Rust CI falhou em 2 testes pré-existentes após a entrada de `tests/e2e/factory-read-permission.e2e.ts`:
- `tests/e2e/seed-flow.e2e.ts` → `expect(reloadAfterDeleteResponse.status()).toBe(200)` recebeu **429** (rate limit geral 100 req/min por IP; `flora-api/src/middleware/rate_limit.rs` `DEFAULT_GENERAL_LIMIT = 100`).
- `tests/e2e/workspace-export.e2e.ts` → redirect para `/select-org` em vez de `/tasks` após o fail anterior.
- A suíte teve 14 passed + 2 failed; os 2 novos cenários passaram.

## Causa raiz `[INF]`

Os novos cenários carregam o app real e, além de mockar `/api/v1/roles/me` e `/api/factory-jobs`, deixavam os demais fetches do layout (`/api/v1/notifications`, `/api/v1/dms/unread-count`, etc.) atingirem a API real. A suíte completa serial (`workers: 1`) já opera perto do bucket de 100 req/min por IP; os requests extras dos dois cenários empurraram o `seed-flow` para 429. O teste também tinha título afirmando "recebe 403 no proxy" quando o 403 era fulfill de fixture; o proxy real é coberto por Vitest.

## Decisão

Corrigir apenas o teste E2E: interceptar todas as chamadas `**/api/**` no browser (mock determinístico para `/api/v1/roles/me`, `/api/factory-jobs` e fallback `{}` para o resto), eliminando requests ao bucket compartilhado da API; renomear os cenários para explicitar fixtures. Sem mudança de produto, rate limit, CI ou banco.
