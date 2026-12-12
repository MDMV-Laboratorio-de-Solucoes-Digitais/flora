# Shape — 192 UI de troca forçada de senha

1. **Estado:** `AuthState` ganha `mustChangePassword` (runes, persistido em `flora.auth.v1`, default false); `login(..., mustChangePassword=false)` e `clearMustChangePassword()`; `logout` zera.
2. **Login:** `handleLogin` lê `must_change_password === true` do payload e navega para `/change-password` antes do `next_step`.
3. **Página:** nova rota `(auth)/change-password` (fora do `(app)`, sem guard de org) com Cardform igual ao login: senha atual, nova senha, confirmação; guard próprio — sem sessão → `/login`, sem flag → destino normal (org ? `/tasks` : `/select-org`).
4. **Validações cliente:** `isValidFloraPassword(nova)`, nova == confirmação, nova != atual — cada uma com chave i18n pt-BR própria; servidor segue autoridade (401 atual errada → mensagem própria pt-BR; 422 → policy).
5. **Submit:** fetch direto com `Authorization: Bearer` (não usa `ApiClient` para não acionar `lockSession` no 401 de credencial); sucesso → `clearMustChangePassword()` + navegação ao destino normal.
6. **Enforcement:** `enforceAuth` do `(app)/+layout.svelte` redireciona para `/change-password` quando o flag está ligado (antes do check de org), com o campo nas dependências do `$effect`.
7. **Testes:** `client` no job required — login sinaliza+redireciona; página: guards, mismatch, fraca, igual à atual, 401, sucesso (flag limpo persistido + destino); persistência do `AuthState`. Captura real headless do fluxo completo contra API local (script versionado em validations).
