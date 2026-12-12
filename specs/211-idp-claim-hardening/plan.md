# Plan 211 — IdP claim hardening

Base `github/dev@3643cb9f92`. Sem migração, sem piso novo.

1. `flora-core/src/config/oidc.rs`: const de nomes reservados + branch no `validate()` reusando `idp_org_claim_name()`; `#[cfg(test)]` novo (reservado rejeitado — varre a lista; branco rejeitado; nome comum aceito).
2. `flora-tests/src/contract/auth.rs`: estender `db_oidc_callback_configured_claim_absent_falls_back_to_preselection` com assert da sessão nil + fase não-mapeada (novo sub/email únicos, claim presente sem org no DB, asserts completos de fallback).
3. `apps/frontend/src/lib/state/AuthState.svelte.ts`: `this.workspaceId = null` no `login()`.
4. `apps/frontend/tests/unit/AuthState.test.ts`: caso “login clears workspace” espelhando o de `setOrganization`.
5. Verificação: fmt/clippy/workspace test (units de config novas), leg `auth` em PG18 fresco, frontend check/lint/unit server/build, oráculo (inalterado, 166).
