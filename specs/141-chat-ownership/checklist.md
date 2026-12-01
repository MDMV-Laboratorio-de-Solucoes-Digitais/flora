# Checklist — 141: Gestão de mensagens do próprio autor e autoria escopada à organização

- [x] `FR-001`–`FR-006` mapeados a arquivos e critérios verificáveis (`channels.rs`, `user_repository.rs`, `messaging.rs`, `ChatLayout.svelte`, `mappers.ts`, `ChatLayout` helpers).
- [x] Isolamento multi-tenant preservado: autoria escopada por `memberships.organization_id` dentro da `TenantTx`; `sender_id` não muda; leitura não escreve.
- [x] Sem migration, sem dependência nova, sem mudança de contrato HTTP.
- [x] Zero `.unwrap()`/`.expect()`/`panic!`/`unsafe` em produção; Clippy pedantic e `max_width = 100`.
- [x] Svelte 5 Runes (`$props`, `$state`, `$derived`), TS estrito, `pt-BR` i18n, `apiErrorMessage()`.
- [x] WCAG 2.2 AA: rótulos, foco no fluxo de edição/exclusão, regiões vivas; axe sem achados no E2E.
- [x] Lockstep do gate planejado (`messaging: 5 -> 6`, `96` total) em `rust.yml`, `check_gate_integrity.py` e `AGENTS.md`.
- [x] Rollback: revert do merge; sem dados migrados.
