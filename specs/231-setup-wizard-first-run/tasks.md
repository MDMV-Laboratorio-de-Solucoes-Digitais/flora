# Tasks: `231-setup-wizard-first-run`

- [x] T001 Rust: tipos e builder puro da descoberta em `bootstrap.rs` (contexto Origin/Host/forwarded, host_kind, sugestão de organização, 10 checks, allowlist, capabilities) + 8 testes unitários
- [x] T002 Rust: handler `GET /bootstrap/discovery` gate empty→200/no-store e configurado→410; registro no router
- [x] T003 Rust: 2 contratos DB em `flora-tests/src/contract/bootstrap.rs` + floor `bootstrap` 13→15 (`rust.yml`, `check_gate_integrity.py`)
- [x] T004 Frontend: `src/lib/setup/discovery.ts` (tipos, guard, i18n maps, snippets, validação, fetchers) + `tests/unit/setupDiscovery.test.ts`
- [x] T005 Frontend: rota `/(auth)/setup` wizard 3 etapas acessível + i18n `setup.*`
- [x] T006 Frontend: `/login` e landing redirecionam para `/setup` quando vazio; `/setup` já configurado → `/login`; ajustar specs
- [x] T007 Frontend: specs browser (`setup.svelte.spec.ts`, login) + e2e `setup-wizard.e2e.ts` com fixtures e axe
- [x] T008 Validação: fmt/clippy/testes Rust, gate integrity, contrato DB, check/lint/unit/build/e2e; roteiro/evidência/validate/release
- [x] T009 Mídia MDMV (`docs/media/setup-wizard-first-run/`) + screenshots reais antes/depois + PR didático em `dev` + CI/ACR
- [x] T010 Promoção `dev→main` babysitada até GREEN e escalada ao SWE (nunca mesclar) + relatório/STATE/ledger
