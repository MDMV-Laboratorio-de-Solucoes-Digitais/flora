# Test Roadmap — 135-password-generator

- **Escopo:** `FR-001..FR-006`, `T-001..T-004` (`#462..#465`).
- **Superfícies:** Contrato Rust DB (`flora-tests`), Unitário Vitest (`server`), UI/Browser Playwright + axe WCAG 2.2 AA (`(auth)/+page.svelte` Bootstrap e `/settings` `MemberManager.svelte`).

## Passos

| Passo | Ação | Resultado esperado | Automatizável |
|---|---|---|---|
| 1 | `cargo test -p flora-tests 'contract::rbac::db::db_' -- --ignored --test-threads=1` | 6/6 passam: novo usuário local + `password/login` 200, senha fraca 422 `field=password`, e-mail existente + senha 409 anti-takeover | Sim |
| 2 | `python3 scripts/ci/check_gate_integrity.py` | `PASS` com 11 legs / 93 pisos (`rbac: 6`) | Sim |
| 3 | `bun run test:unit -- --run --project server` | 23 arquivos / 94 testes passam (incl. rejection sampling `< 248`, 250 amostras, `validateAddMemberForm`) | Sim |
| 4 | Captura Bootstrap Before/After (`01`, `02`, `05`, `06`) em claro e escuro | `#adminPassword` recebe senha 27 chars em `type="text"` + status acessível | Sim |
| 5 | `bun run test:e2e` (Passo 11: criar `Diana Prince`, gerar/copiar senha, submit `201`, `POST /api/v1/auth/password/login` `200 OK`, axe WCAG 2.2 AA claro/escuro) + capturas `07`/`08` | `4 passed`, `18/18` WCAG 2.2 AA `sem achados` | Sim |
| 6 | Publicar 8 PNGs (`01..08`) em Gist público e verificar `HTTP 200` | 8/8 `raw_url` retornam `HTTP 200` | Sim |
