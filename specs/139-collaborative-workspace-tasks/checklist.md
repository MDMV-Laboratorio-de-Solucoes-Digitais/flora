# Checklist — 139: Quadro colaborativo de tarefas por workspace e controles acessíveis WCAG 2.2 AA

- [x] `FR-001`–`FR-005` mapeados a arquivos e critérios verificáveis.
- [x] Isolamento multi-tenant preservado (`TenantTx`, `ensure_workspace_in_org_in_tx`, `ensure_user_in_org_in_tx`, `require_member_in_tx`).
- [x] Zero `.unwrap()`/`.expect()`/`panic!`/`unsafe` em produção; Clippy pedantic `<= 100` linhas por função.
- [x] Svelte 5 Runes (`$props`, `$state`, `$derived`), strict TS, `pt-BR` i18n e `apiErrorMessage()`.
- [x] WCAG 2.2 AA: alternativa sem arraste (SC 2.5.7) e ausência de `nested-interactive` (`axe-core`).
- [x] Lockstep do gate (`rust.yml`, `check_gate_integrity.py`, `AGENTS.md`) planejado (`tasks: 7 -> 8`, `94 total`).
