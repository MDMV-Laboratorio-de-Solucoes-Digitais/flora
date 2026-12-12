# Plan — 194 troca voluntária de senha em settings

## Arquivos

- `apps/frontend/src/lib/components/auth/PasswordChangeForm.svelte` — NOVO: form extraído (campos, validações, submit, erro `role="alert"`, reset no sucesso, `onsuccess`).
- `apps/frontend/src/routes/(auth)/change-password/+page.svelte` — guards + Card + `<PasswordChangeForm onsuccess={...}>` (limpa flag, navega).
- `apps/frontend/src/lib/state/AuthState.svelte.ts` — `authMethod` persistido + parâmetro em `login`/`setSession`.
- `apps/frontend/src/routes/(auth)/login/+page.svelte` — passa `'password'` nos dois logins locais.
- `apps/frontend/src/routes/(auth)/callback/+page.svelte` — passa `'oidc'`.
- `apps/frontend/src/lib/components/settings/PasswordChangeSettings.svelte` — NOVO: seção condicional + confirmação `role="status"`.
- `apps/frontend/src/routes/(app)/settings/+page.svelte` — monta a seção.
- `apps/frontend/src/lib/i18n/pt-BR.ts` — `settings.password.*` + `settings.passwordChanged`.
- Testes: `PasswordChangeSettings.svelte.spec.ts` novo; assert de `authMethod` no spec de login.
- `.specify/validations/212-settings-password/capture.mjs` — captura real (molde do ciclo 210 estendido ao settings).

## Notas

- Os `id`s/placeholders do form não mudam (contrato dos testes da spec 192 e foco por `querySelector`).
- Usuário com flag forçado nunca alcança settings (guard do `(app)`), então os dois fluxos são disjuntos por construção.
