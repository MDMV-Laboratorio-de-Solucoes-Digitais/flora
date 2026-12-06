# Tasks - 162

- [x] T001 Config `trusted_proxy_hops` (default 0, cap 8) + testes em `flora-core/src/config/app.rs`.
- [x] T002 `resolve_client_ip` hops-aware + remoção de `x-user-id` + testes unitários e HTTP oneshot (spoof) em `rate_limit.rs`.
- [x] T003 Fiação: `RateLimiterState`, `routes/mod.rs`, `ConnectInfo` em `main.rs`, reuso no `bootstrap.rs`.
- [x] T004 Docs: `.env.example` + `AGENTS.md`; artefatos SDD completos.
- [x] T005 Gates locais (fmt/clippy/test/gate-integrity/deploy-workflows) + `evidence.md`/`validate.md`/`release.md`.
- [ ] T006 PR para `dev`: CI GREEN no head exato + ACR + merge; promoção `dev→main` escalada ao SWE.
