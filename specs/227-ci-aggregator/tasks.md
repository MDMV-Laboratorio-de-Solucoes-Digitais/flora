# Tasks 227 — agregadores CI (B3)

- [x] T001 Jobs `ci-gate` e `rust-gate` (`if: always()`, step único via env) nos workflows ci/rust
- [x] T002 Oráculo: REQUIRED vira agregadores; JOB_CHECKS cobre workers+agregadores
- [x] T003 Canários: REQUIRED_BY_FILE (agregadores) + WORKER_BY_FILE (workers), self-test verde
- [x] T004 Workflow dispatch-only de troca de proteção (dry-run default, PUT preservando config)
- [x] T005 Provas: validators locais + PR como canário + dry-run do switch arquivado
- [ ] T006 PR com tríade; promoção escalada (janela de proteção é passo posterior separado)
