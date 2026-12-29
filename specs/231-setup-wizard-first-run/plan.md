# Plan: `231-setup-wizard-first-run`

- **Rust (`flora-api`)**:
  - `flora-api/src/routes/bootstrap.rs`: tipos públicos `DiscoveryStatus`, `DiscoveryCheck`, `DiscoveryDetected`, `BootstrapDiscoveryResponse`; funções puras (`request_context_from_headers`, `origin_from_url`, `host_kind`, `suggest_organization_name`, `build_discovery`) + handler `bootstrap_discovery` na mesma `create_bootstrap_router` (`GET /bootstrap/discovery`), gate `installation_is_empty` (reutiliza `flora_count_non_system_organizations()`), `Cache-Control: no-store`, `410 Gone` após setup (`{"error":"setup_completed",...}`).
  - Testes unitários no módulo (`#[cfg(test)]`) para parsers/checks/allowlist; sem novas dependências (`url`, `axum`, `serde` já disponíveis).
- **Rust (`flora-tests`)**: 2 contratos DB `#[ignore]` em `flora-tests/src/contract/bootstrap.rs` — `db_bootstrap_discovery_gates_and_exposes_only_allowlisted_fields` (200 vazio + no-store + sem segredos + 410 depois do POST) e `db_bootstrap_discovery_is_gone_with_preexisting_organization`; atualizar floor `bootstrap` 13→15 em `.github/workflows/rust.yml` e `scripts/ci/check_gate_integrity.py` (`FLOORS`).
- **Frontend (`apps/frontend`)**:
  - `src/lib/setup/discovery.ts`: tipos + guard `parseSetupDiscovery`, tabelas tipadas de i18n por check/status, `suggestedOrgName`, `envSnippet`, `summarizeDiscovery`, `isValidSetupEmail`, `fetchSetupAvailable`.
  - `src/routes/(auth)/setup/+page.svelte`: wizard 3 etapas acessível com `Card`/`Button`/`Input`/`Label`/`Badge`/`PasswordGeneratorField`; foco programático em título/erro; `role=status` na detecção; snippets; submissão `POST /api/v1/bootstrap`.
  - `src/routes/(auth)/login/+page.svelte`: remove cartão/senha/bootstrap; redireciona para `/setup` quando `fetchSetupAvailable` true.
  - `src/routes/(marketing)/+page.svelte`: redireciona para `/setup` em `onMount` quando disponível (após `hostRouting`).
  - `src/lib/i18n/pt-BR.ts`: chaves `setup.*` e `error.setup*`.
  - Testes: `tests/unit/setupDiscovery.test.ts` (server project); `src/routes/(auth)/setup.svelte.spec.ts` + ajuste `login-error.svelte.spec.ts` (client project); `tests/e2e/setup-wizard.e2e.ts` (fixtures + axe).
- **Validação**: `cargo fmt/clippy/build/test --workspace`, `check_gate_integrity.py`, contrato DB `bootstrap` com PG 18 local, `bun run check/lint/test:unit/build`, e2e Playwright + capturas; documentação R4/R7, mídia MDMV (`docs/media/setup-wizard-first-run`), PR em `dev`.
- **Fora**: SMTP/CPaaS/DNS, migration, novas deps, alteração de contrato/probe/CORS.
