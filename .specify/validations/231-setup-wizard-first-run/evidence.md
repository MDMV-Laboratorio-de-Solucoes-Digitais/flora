# Evidence — 231-setup-wizard-first-run

**Data:** 2026-12-28/29 · **Worktree:** `.specify/queue/worktrees/231-setup-wizard-first-run` · **Branch:** `feature/231-setup-wizard-first-run` · **Base:** `origin/dev@5d27e8a4a`

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `cargo fmt --all -- --check` | sem saída (rc 0) | PASS |
| 2 | `cargo clippy --workspace --all-targets -- -D warnings` | rc 0 (só warnings pré-existentes de manifest) | PASS |
| 3 | `cargo test -p flora-api routes::bootstrap::tests` | `8 passed, 110 filtered out (2 suites)` — parsers Origin/Host/forwarded, host_kind, sugestão, checks, capabilities, allowlist sem segredos | PASS |
| 4 | `cargo build --workspace && cargo test --workspace` | rc 0; flora-api 118 passed, flora-core 57+22, flora-tests 43 passed / 183 ignored, 0 failed | PASS |
| 5 | `cargo test -p flora-tests 'contract::bootstrap::tests::db_' -- --ignored --test-threads=1` (PG18 descartável em 127.0.0.1:55439) | `test result: ok. 15 passed; 0 failed` (13 existentes + `db_bootstrap_discovery_gates_and_exposes_only_allowlisted_fields` + `db_bootstrap_discovery_is_gone_with_preexisting_organization`) | PASS |
| 6 | `python3 scripts/ci/check_gate_integrity.py` | `gate-integrity: PASS`; `all 15 db contract floors intact (174 total)`; `run_leg bootstrap ... 15` | PASS |
| 7 | `check_ci_path_policy.py`, `check_ci_canaries.py` (+`--self-test`), `check_deploy_workflows.py` (+`--self-test`) | `ci-path-policy: PASS (10 checks)`; rc 0 nos demais | PASS |
| 8 | `cargo deny check bans licenses sources` | `bans ok, licenses ok, sources ok` | PASS |
| 9 | `bun run check` (`svelte-kit sync && svelte-check`) | `0 errors and 1 warning` (warning pré-existente `{@const}` em MemberManager.svelte) | PASS |
| 10 | `bun run lint` | `All matched files use Prettier code style!` + eslint rc 0 | PASS |
| 11 | `bun run test:unit -- --run --project server` | `40 passed (40)` arquivos / `210 passed (210)` testes (inclui `setupDiscovery.test.ts` 7) | PASS |
| 12 | `bun run test:unit -- --run --project client` | `8 passed (8)` arquivos / `46 passed (46)` testes (inclui `setup.svelte.spec.ts` 7 e login atualizado 11) | PASS |
| 13 | `bun run build` | adapter-node `✔ done` | PASS |
| 14 | `playwright test tests/e2e/setup-wizard.e2e.ts` (API real :3000 + preview :4173, PG local, fixtures `/api/**` no browser) | `5 passed (14.8s)`; `WCAG 2.2 AA em /setup (etapa 1/2/3 e erro de validação): sem achados`; link do resumo com altura ≥24px e foco no campo correspondente | PASS |
| 15 | Capturas reais 1400×900 (build base `5d27e8a4a` para antes; build do head para depois; API real em banco vazio descartável `flora_setup_shots`; `playwright` Chromium headless) | `01-antes-login.png` (1400×900), `02-depois-setup-ambiente.png` (1400×900, full page 1477), `03-depois-setup-organizacao.png` (1400×900), `04-depois-setup-revisao.png` (1400×900) | PASS |
| 16 | `python3 .../pr-media-renderer/render.py --kit docs/media/setup-wizard-first-run/kit.json` | `kit: 9 page(s) rendered`; 9 HTML + 9 PNG 1400×900 com logo MDMV | PASS |
| 17 | Revisão das capturas: checagem de honestidade do payload real em DB vazia | `available=true`; checks: `public_url ok`, `cors_origin ok`, `local_password_login ok`, `oidc optional`, `database ok`, `storage ok/local`, `search optional/postgres`, `realtime optional/in_process`, `hitl optional`, `email unavailable` | PASS |
| 18 | CI remoto no head exato (`ci-gate`/`rust-gate`), ACR independente, merge em `dev`, promoção `dev→main` (#996) babysitada | observado após abrir o PR (babysitter determinístico); registrado no relatório/ledger | `[NV]` neste arquivo; ver estado final do ciclo |

**Correções derivadas da evidência:** `search`/`realtime` passaram a usar capabilities de runtime (`search_service`/`messaging_service`) em vez de flags de config; OIDC só é `ok` com issuer+client_id+client_secret (elimina falso positivo do default `localhost:8080`/`flora@localhost`); etapa 3 trocou `<dl>` aninhado por `<ul>` (axe `definition-list`/`dlitem`) — re-executados e2e/axe, unit Rust, DB discovery e capturas após as correções.

**Rodada ACR 1 (independente, contexto limpo, `opencode-go/deepseek-v4.1-flash`, head `c7f7dd4f7`):** veredito APPROVE, sem blocker determinístico crítico/high; achados advisory corrigidos em rodada 2: (a) links do resumo de erros apontavam para âncoras inexistentes e tinham alvo <24px → mapa `FIELD_INPUT_IDS` + foco programático no campo + `min-h-6` + asserção browser/e2e e axe do estado de erro; (b) checkbox de senha gerada ganhou `id`/`aria-describedby` no erro; (c) `base_url` inválido/credenciado não é mais ecoado no payload (`current: null`, `needs_attention`, teste com sentinela); (d) backend de storage desconhecido vira `needs_attention`; (e) trilha 500 do discovery também recebe `Cache-Control: no-store`; (f) drift de spec/plan corrigido (OIDC com secret, floor 15/total 174, nomes reais). Revalidação após correções: `cargo fmt`/`clippy` rc 0, `cargo test -p flora-api bootstrap` 8 passed, 2 DB discovery contracts passed, prettier/eslint rc 0, `svelte-check` 0 erros, client spec `setup.svelte.spec.ts` 7 passed, e2e `setup-wizard` 5 passed (inclui axe do erro de validação), `bun run build` ok.

**Nota de execução local:** o wrapper `~/.local/bin/cargo` serializa builds por `flock` (`/run/user/1000/cargo-build.lock`); um servidor iniciado via `cargo run` herda o fd do lock e bloqueia builds seguintes — para servidores locais foi usado o binário `target/debug/flora-api` diretamente e `CARGO_QUEUE_OFF=1` nas baterias, sem alterar o repositório.
