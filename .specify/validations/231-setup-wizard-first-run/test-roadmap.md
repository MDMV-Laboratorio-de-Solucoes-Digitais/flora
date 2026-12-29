# Test roadmap — 231-setup-wizard-first-run

**Escopo:** primeira configuração guiada do Flora — endpoint read-only `GET /api/v1/bootstrap/discovery` (gate no vazio, 410 depois, allowlist sem segredos), wizard acessível `/setup` (3 etapas), redirecionamentos de primeira execução (`/login` e `/` → `/setup`; `/setup` configurado → `/login`), i18n pt-BR e midia/evidência. Consumidor: operador que instala o Flora Seed numa VPS vazia.

**Pré-condições:** worktree `.specify/queue/worktrees/231-setup-wizard-first-run`, base `origin/dev@5d27e8a4a`; PostgreSQL 18 acessível via `FLORA_DATABASE__POSTGRES_URL`/`DATABASE_URL` (container local de teste); Rust 1.98.1+ e Bun/Node ≥22.20; `DISABLE_TELEMETRY=1 DO_NOT_TRACK=1`; servidores de API/preview em portas 3000/4173 para o e2e.

| # | Ação | Esperado | Superfície | Automatização |
|---|---|---|---|---|
| 1 | `cargo fmt --all -- --check` | rc 0 | CLI | auto |
| 2 | `cargo clippy --workspace --all-targets -- -D warnings` | rc 0 | Rust lint | auto |
| 3 | `cargo test -p flora-api routes::bootstrap::tests` | 8 passed (parser Origin/Host/forwarded, host_kind, sugestão, checks, allowlist sem segredos) | Rust unit | auto |
| 4 | `cargo build --workspace && cargo test --workspace` | 0 failed (não-DB) | Rust build/test | auto |
| 5 | `cargo test -p flora-tests 'contract::bootstrap::tests::db_' -- --ignored --test-threads=1` | 15 passed (13 existentes + 2 novos: 200 vazio/no-store/sem segredos/410 após bootstrap; 410 com org pré-existente) | DB contract PG18 | auto |
| 6 | `python3 scripts/ci/check_gate_integrity.py` | PASS; floor `bootstrap` 15 e total 174 | gate oracle | auto |
| 7 | `python3 scripts/ci/check_ci_path_policy.py && python3 scripts/ci/check_ci_canaries.py && python3 scripts/ci/check_ci_canaries.py --self-test && python3 scripts/ci/check_deploy_workflows.py && python3 scripts/ci/check_deploy_workflows.py --self-test` | todos PASS | CI policy/canaries/deploy | auto |
| 8 | `cargo deny check bans licenses sources` | PASS | supply chain | auto |
| 9 | `bun run check` (apps/frontend) | 0 errors (só warning pré-existente de `{@const}` em MemberManager) | svelte-check | auto |
| 10 | `bun run lint` | prettier + eslint rc 0 | lint | auto |
| 11 | `bun run test:unit -- --run --project server` | 40 arquivos / 210 testes PASS (inclui `setupDiscovery.test.ts` 7) | Vitest server | auto |
| 12 | `bun run test:unit -- --run --project client` | 8 arquivos / 46 testes PASS (inclui `setup.svelte.spec.ts` e login atualizado) | Vitest browser | auto |
| 13 | `bun run build` | adapter-node `✔ done` | build | auto |
| 14 | Playwright `tests/e2e/setup-wizard.e2e.ts` (API+preview reais, fixtures de `/api/**` no browser, PG 18) | 5 passed (setup + 4 cenários); axe WCAG 2.2 AA sem achados nas etapas 1–3 e no estado de erro de validação | e2e + axe | auto |
| 15 | Capturas reais antes/depois 1400×900 (build base x build do head, API real em DB vazia descartável) | PNGs em `.specify/validations/231-setup-wizard-first-run/screenshots/` | UI real | manual/script |
| 16 | Kit de mídia MDMV `docs/media/setup-wizard-first-run/` (`kit.json`, `specs/`, `out/*.html|png`) | renderer determinístico 1400×900; identidade/logo MDMV; alt/legenda | mídia PR | script |
| 17 | Tríade no PR em `dev`: CI verde no head exato + roteiro/evidência + ACR independente | checks `ci-gate`/`rust-gate` success no head; ACR registrada | remoto | babysitter |

**Rollback:** reverter os commits da branch; sem migration/estado persistido; `POST /bootstrap` e `/bootstrap/status` ficam inalterados.
