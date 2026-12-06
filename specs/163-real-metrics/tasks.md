# Tasks - 163

- [x] T001 `MetricsState` + `metrics_middleware` + `render()` em `flora-api/src/middleware/metrics.rs` (atômicos, guard de in-flight, exclusões).
- [x] T002 Fiação em `middleware/mod.rs` e `routes/mod.rs` (layers após o rate limiting, estado via Extension).
- [x] T003 Handler `/metrics` via `render()` em `routes/health.rs` + migração do teste legado.
- [x] T004 Testes: `render()` (formato/zero-init/legado) e middleware oneshot (contagem, exclusões, isolamento de classes).
- [x] T005 Governança/docs: emenda à ADR-0001, `ROADMAP.md`, `OBJETIVO.md`; gates locais + `evidence.md`/`validate.md`/`release.md`.
- [ ] T006 PR para `dev`: CI GREEN no head exato + ACR + merge; reconciliação `main→dev`; promoção `dev→main` escalada ao SWE.
