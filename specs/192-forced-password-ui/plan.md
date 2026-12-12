# Plan — 192 UI de troca forçada de senha

## Arquivos

- `apps/frontend/src/lib/state/AuthState.svelte.ts` — campo + persistência + `login(..., mustChangePassword)` + `clearMustChangePassword()`.
- `apps/frontend/src/routes/(auth)/login/+page.svelte` — lê `must_change_password` e roteia para `/change-password`.
- `apps/frontend/src/routes/(auth)/change-password/+page.svelte` — página nova (guards, validações, submit via fetch direto).
- `apps/frontend/src/routes/(app)/+layout.svelte` — `enforceAuth` desvia com flag ligado; dependência no `$effect`.
- `apps/frontend/src/lib/i18n/pt-BR.ts` — chaves `auth.changePassword.*` + `error.changePassword*`.
- `apps/frontend/src/routes/(auth)/login-error.svelte.spec.ts` — 1 caso: login sinalizado → estado + goto `/change-password`.
- `apps/frontend/src/routes/(auth)/change-password.svelte.spec.ts` — guards/validações/401/sucesso/persistência.
- `.specify/validations/210-forced-password-ui/capture.mjs` — captura real headless (script versionado; PNGs fora do git).

## Notas

- Nenhum arquivo `.rs`, migration ou workflow muda; contrato backend da spec 191 é consumido como está.
- `authState.login` mantém compatibilidade de assinatura (4º parâmetro opcional default false) — callback OIDC e bootstrap intactos.
