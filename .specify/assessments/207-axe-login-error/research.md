# Research — 207 axe nas variantes ?error= do login

Fontes primárias (código em dev@3609a901a, 2026-12-12):

- `apps/frontend/src/routes/(auth)/login/+page.svelte:38-41`: `?error=session_expired` ⇒ `error.sessionExpired` ("Sua sessão expirou. Entre novamente."); qualquer outro valor ⇒ `error.ssoFailed`. Duas superfícies de mensagem distintas, ambas no mesmo componente já auditado sem parâmetro.
- O caso público existente (spec 202) usa `browser.newContext()` sem sessão — a variante com erro não toca sessão nem rotação de jti; custo de suíte mínimo (2 navegações sessionless no arquivo tardio).
- `auditAccessibility`/`summarizeWcagAudit` já falham em qualquer finding (`expect(findings).toEqual([])`): a cobertura nova herda o rigor sem afrouxar nada.
