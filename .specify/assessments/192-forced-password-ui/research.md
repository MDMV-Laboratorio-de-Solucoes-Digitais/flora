# Research — 192 UI de troca forçada de senha

Fontes primárias (código em github/dev@7b13fa0a4, 2026-12-11):

- Login: `(auth)/login/+page.svelte` — `handleLogin` chama `authState.login(token, {id}, org)` e navega por `next_step`; o campo novo do payload é ignorado.
- Estado: `AuthState.svelte.ts` persiste `{token,user,organizationId,workspaceId}` em `localStorage` (`flora.auth.v1`) — lugar natural para o flag persistido, com setter dedicado.
- Guard: `(app)/+layout.svelte::enforceAuth` já redireciona não-autenticados e sem-org; o enforcement do flag cabe no mesmo ponto (antes do redirect de org).
- Policy client-side idêntica à do servidor já existe: `isValidFloraPassword` (15..1024 + complexidade) em `utils/passwordGenerator.ts` — reuso sem duplicar regra.
- Erros: `backendErrorMessage`/`ApiError`; para o 401 de senha atual errada, fetch direto (padrão da página de login) evita o `lockSession()` do `ApiClient` (401 ali significa sessão inválida, aqui significa credencial errada).
- Testes: suíte `client` (Vitest browser, Chromium) roda no job required `frontend-build` desde o ciclo 206 — componente real com fetch stubado na rede (padrão de `login-error.svelte.spec.ts`).
