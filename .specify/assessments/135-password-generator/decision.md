# Decision — 135: Gerador de Senhas Fortes e Provisionamento Local

- **Veredito:** `go`
- **Verdict:** `go`
- **Data:** 2026-12-01
- **Origem:** Imposição `GO` do SWE legitimada pelos critérios de segurança, UX, WCAG 2.2 AA e viabilidade técnica.

## Scorecard (6 critérios)

| Critério | Nota (1–5) | Justificativa |
|---|---|---|
| Viabilidade técnica | 5 | `PasswordService::hash`, `TenantTx`, `crypto.getRandomValues` e Svelte 5 Runes já existem no stack sem novas dependências. |
| Segurança criptográfica e anti-takeover | 5 | CSPRNG sem viés de módulo, ~142,9 bits, Argon2id no backend, `Debug` redacted e bloqueio `409 Conflict` em e-mail existente. |
| Desejabilidade e impacto no usuário | 5 | Desbloqueia First Seed Bootstrap e criação direta de usuários locais em `/settings` sem atrito nem erros 422. |
| Acessibilidade (WCAG 2.2 AA) | 5 | Atende SC 3.3.8, 4.1.3, 2.5.3 e 1.4.3/1.4.11; validado por `axe-core` nos dois temas. |
| Simplicidade / Aderência Seed 80/20 | 5 | Zero dependências novas, zero migrations, retrocompatível com `AddMemberRequest` existente. |
| Testabilidade determinística | 5 | Contrato DB real (`rbac: 5 -> 6`), Vitest unitário com mock CSPRNG e Playwright E2E com login `POST /api/v1/auth/password/login` 200 OK. |
