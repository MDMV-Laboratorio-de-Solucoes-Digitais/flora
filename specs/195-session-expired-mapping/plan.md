# Plan — 195 401 de sessão expirada no form de senha

## Arquivos

- `apps/frontend/src/lib/components/auth/PasswordChangeForm.svelte` — lê o corpo no `!ok`; discrimina `invalid_credentials` (handler) de sessão (extractor); sessão ⇒ logout + `goto('/login?error=session_expired')` via `$app/navigation`.
- `apps/frontend/src/routes/(auth)/login/+page.svelte` — `error=session_expired` ⇒ `error.sessionExpired`; demais códigos inalterados.
- `apps/frontend/src/lib/i18n/pt-BR.ts` — chave `error.sessionExpired`.
- Testes: `change-password.svelte.spec.ts` (+caso sessão texto puro), `PasswordChangeSettings.svelte.spec.ts` (+caso sessão), `login-error.svelte.spec.ts` (+caso parâmetro `?error=session_expired` via `history.pushState` com restauração).

## Notas

- O corpo do extractor é texto puro ⇒ `readError` devolve `{}` e `error` é `undefined` — o ramo de sessão cobre esse caso e os códigos JSON futuros que não sejam `invalid_credentials`.
- `logout()` sobre sessão já morta no servidor é seguro (limpeza local síncrona; POST best-effort ignorado em falha).
