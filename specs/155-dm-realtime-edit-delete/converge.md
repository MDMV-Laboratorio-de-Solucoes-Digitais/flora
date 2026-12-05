# Converge - 155

## 2026-12-04 - entrega local

- Hub/WS: `DirectMessageUpdated`/`DirectMessageDeleted` no alvo Conversation; canais ignoram.
- REST PATCH/DELETE publica após commit; 200/204/DTO inalterados.
- Cliente: listeners update/delete; página aplica badge, remove linha e recalcula preview; sem `messageStore`.
- E2E: Bob edita e exclui; Alice vê sem reload; 4 passed (6.7m); 23 audits WCAG.
- Gates locais: fmt, clippy, 60 testes Rust, check/lint/122 unit/build.
- Pendências: checks remotos e ACR `[NV]`.