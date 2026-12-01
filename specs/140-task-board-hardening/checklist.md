# Checklist — 140: Endurecimento do quadro de tarefas

- [x] `FR-001`–`FR-007` mapeados a arquivos e critérios verificáveis (`tasks.rs`, `user_repository.rs`, `KanbanBoard.svelte`, `status-patch.svelte.ts`, `+page.svelte`).
- [x] Isolamento multi-tenant preservado: leitura continua dentro de `TenantTx`; nome escopado por `memberships.organization_id`; nenhuma escrita em leitura.
- [x] Sem migration SQL, sem dependência nova, sem mudança de contrato HTTP (status/erros intactos).
- [x] Zero `.unwrap()`/`.expect()`/`panic!`/`unsafe` em produção; Clippy pedantic e `max_width = 100`.
- [x] Svelte 5 Runes (`$props`, `$state`, `$derived`), TS estrito, `pt-BR` i18n, `apiErrorMessage()`.
- [x] WCAG 2.2 AA: foco devolvido no fluxo de exclusão, `role="alert"`/`role="status"`, `aria-busy`; axe sem achados no E2E.
- [x] Lockstep do gate planejado (`tasks: 8 -> 9`, `95 total`) em `rust.yml`, `check_gate_integrity.py` e `AGENTS.md`.
- [x] Rollback: revert do merge; sem dados migrados.
