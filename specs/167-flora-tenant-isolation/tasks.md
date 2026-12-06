# Tasks - 167 flora tenant isolation

## Fase 1 - SDD

- [x] T001 Criar `specs/167-flora-tenant-isolation/spec.md` com histórias, FRs e non-goals.
- [x] T002 Criar `plan.md` com desenho e âncoras de governança.
- [x] T003 Criar `tasks.md` e registrar a ordem de execução.

## Fase 2 - Schema e mapeamento IdP

- [x] T004 Migração `20261206000500_tenant_isolation_rls.sql`: `organizations.idp_org_id` + UNIQUE.
- [x] T005 `Organization` com `idp_org_id` + builder; `Organization::new` mantém `None`.
- [x] T006 `PgOrganizationRepository` inclui a coluna em SELECT/INSERT e adiciona `find_by_idp_org_id` no trait.
- [x] T007 `bootstrap.rs` grava `idp_org_id` no INSERT inicial.

## Fase 3 - Tenant da sessão

- [x] T008 `ensure_session_member` em `tenant.rs` + `AuthExtractor::require_member_org` (fail-closed 403).
- [x] T009 `org.rs::get_org`: prova de membership e path × sessão antes do GUC.
- [x] T010 `auth.rs::select_organization`: membership antes do `begin_tenant`.
- [x] T011 `websocket.rs`: membership no handshake e na revalidação periódica.

## Fase 4 - RLS

- [x] T012 Policies RESTRICTIVE + permissiva base, `FORCE`, `USING`/`WITH CHECK` com `NULLIF`.
- [x] T013 `scripts/db/bootstrap_tenant_roles.sql` com `flora_app` `NOBYPASSRLS` e grants.
- [x] T014 Teste de catálogo: `relrowsecurity`, `relforcerowsecurity`, policy restritiva.

## Fase 5 - Superfícies e testes

- [x] T015 `channel_topic()` em `flora-messaging` + teste de prefixo por org.
- [x] T016 Teste unitário do filtro de org no hub WS.
- [x] T017 Módulo `flora-tests/src/contract/tenant_isolation.rs`: 9 contratos DB.
- [x] T018 Perna `tenant_isolation` em `rust.yml` + `FLOORS` e recontagem.
- [x] T019 Atualizar `AGENTS.md` (RLS com policies, mapeamento IdP).

## Fase 6 - Verificação

- [x] T020 Commit com caminhos explícitos (Conventional PT-BR) antes dos testes.
- [x] T021 `cargo fmt --all -- --check`.
- [x] T022 `cargo clippy --workspace --all-targets -- -D warnings`.
- [x] T023 `cargo test --workspace`.
- [x] T024 Contratos DB no banco descartável `flora_tenant_ws2` (`--ignored --test-threads=1`).
- [x] T025 `python3 scripts/ci/check_gate_integrity.py`.
