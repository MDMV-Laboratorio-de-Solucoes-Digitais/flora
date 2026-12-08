# Research - CI/CD repaginado (flora)

## Parte A — evidência local `[EV]` (2026-12-08)

### Tempos por step (último run push de `rust.yml`, run 47981309141)

| Job | Step | Tempo |
|---|---|---|
| rust-build | clippy `--all-targets` | 78 s |
| rust-build | build | 85 s |
| rust-build | test | 50 s |
| rust-build | gate integrity | 31 s |
| db-tests | contratos (13 legs) | 4m06 |
| e2e-browser | build API + minter | 3m02 |
| e2e-browser | smoke Playwright | 5m22 |
| supply-chain-vet | vet | 7 s |

### Fatos estruturais

1. **Runs duplicados**: `on: [push, pull_request]` nos dois workflows → o mesmo head roda 2×; cada merge em `dev` roda tudo de novo.
2. **Sem cache**: nenhum `actions/cache`, `rust-cache`, `sccache` ou cache do Bun.
3. **Sem nextest / sharding / path filters / reusable workflows / merge queue**.
4. **`db-tests`**: 13 processos `cargo test` sequenciais, `--test-threads=1`; o piso por leg é o anti-vacuidade.
5. **`e2e-browser`** (advisory) é o job mais longo e duplica compilação com `rust-build`; roda em todo PR.
6. **`strict: true`** na proteção força atualização do branch a cada promoção/merge, o que re-dispara runs (observado no ciclo 168: #608 ficou BEHIND e exigiu merge de `dev` + re-run).
7. **Deploys de staging em todo push em `dev`** (2 workflows) + mirror, somando minutos fora do gate.
8. **Custo de runner**: repo público no GitHub → runners standard gratuitos; o custo real é **tempo de espera e ruído**, não fatura.

## Parte B — pesquisa externa

Em andamento em 6 frentes delegadas (GitHub Actions, Rust, frontend, PostgreSQL, runners/alternativas, confiabilidade). Consolidado aqui quando os subagentes retornarem, com fontes e cobertura idiomática declarada.

### Frente 3 - Frontend (SvelteKit/Bun/Vitest/Playwright)

Achados principais (fontes no brief do subagente, 2025-2026):
- Cachear `~/.bun/install/cache` com chave do `bun.lock` e usar `bun ci`: ganho na maior parte do install; `setup-bun` **não** tem opção `cache: 'bun'`.
- `svelte-check --incremental` com diretório de cache restaurado: 16,8s → 3,1s em app real, 500 componentes.
- ESLint `--cache --cache-strategy content` persistido: ganho grande em CI (estratégia default por metadata é inútil em runner limpo).
- Path filters **somente em nível de job**: filtro em nível de workflow deixa required check `Pending` e bloqueia o PR.
- Reutilizar o artefato de build no e2e em vez de rebuildar.
- e2e já é advisory: movê-lo para merge queue/nightly (com run sob label) tira o job mais longo do caminho crítico do PR.
- Vitest: manter coverage off e ajustar workers; sharding só se a suíte crescer.
- Playwright: docs **não** recomendam cachear browsers; preferir imagem Docker oficial ou `--with-deps`.
- Vite build cache persistente não existe; reutilizar `dist/` por artefato é o caminho.

Cobertura idiomática declarada: inglês completo; japonês usado; alemão sem material; pt-BR/es/fr não pesquisados nesta frente.

### Frente 5 - Runners, provedores e alternativas

- GitHub-hosted standard continua o default (repo público: minutos gratuitos); larger runners são cobrados mesmo em repo público.
- Runners alternativos (Depot, Blacksmith, Namespace, Ubicloud, WarpBuild): ganhos de velocidade/preço são claims de fornecedor `[NV]` até medir; BuildJet encerrou em 2026 (rejeitar); self-hosted e Forgejo `act_runner` ficam como defer (custo operacional/duplicidade).
- **Merge queue do GitHub** é o item mais alinhado: mantém `strict` sem rebases manuais, roda `merge_group`, é grátis em repo público; ferramentas pagas (Mergify/Aviator/Graphite) só se o volume crescer.
- Nx/Turborepo/Bazel/Pants/Moon: valor baixo para 1 workspace Rust + 1 frontend (defer/reject).
- Test impact analysis (Launchable/Datadog TIA): probabilístico; rejeitar para required checks.
- Dagger: defer; Earthly: avoid (encerrou o Cloud em 2025).
- Renovate (com suporte a Forgejo) como adapt; Dependabot security fica.
- Cobertura idiomática: apenas inglês e pt-BR executados; todos os materiais utilizáveis em inglês.

### Frente 2 - Rust

- `Swatinem/rust-cache` com `shared-key` comum a todos os jobs Rust e `save-if` só em main; relato de 20 min → 3–5 min warm (limite de cache por repo ~10 GB).
- `CARGO_INCREMENTAL=0` (rustc 1.98.1 ainda não desativa incremental em CI; overhead relatado de 15–20%).
- `cargo-nextest` para os testes (1,37–3,38× mais rápido; sem doctests → manter `cargo test --doc`), com archive + `--partition slice:m/n` para sharding.
- Remover `cargo build`/`cargo check` que duplicam clippy/nextest; rodar clippy uma vez.
- sccache como segunda etapa (ganho cross-job; medir hit rate antes).
- mold/lld: só se linking dominar após caches quentes (lld já é default em x86_64 desde 1.90).
- Perfil de CI com `debug = "line-tables-only"`/`0`: ganho relatado de 16–20% em build limpo.
- `SQLX_OFFLINE=true` + `.sqlx` versionado, mantendo `sqlx prepare --check`.
- DB: clonar template por slot (`CREATE DATABASE ... TEMPLATE`) + grupos do nextest em vez de `--test-threads=1`.
- `concurrency: cancel-in-progress` em PRs (nunca em main/deploy).
- Cobertura: inglês e chinês; buscas em pt/es/de/fr/ja retornaram material em inglês.

### Frente 6 - Confiabilidade e flakes

- Manter required apenas checks de correção do diff (build, lint, unit/contrato); e2e, vet, OSV e protection audit seguem advisory.
- **Nunca** path-filter no nível do workflow required; usar nível de job.
- Um único job-gate (`needs:`, `if: always()`) como único contexto required evita o furo "job pulado = Success".
- `concurrency` por ref com `cancel-in-progress` só em PR; `push` restrito a dev/main.
- Merge queue + trigger `merge_group` quando o volume de PRs justificar.
- nextest `retries = 1–2` com `flaky-result = "fail"` no perfil de CI; Playwright `retries: 2` em CI, `trace: on-first-retry`, `failOnFlakyTests` à noite.
- Quarentena com dono e validade; piso somado / contagem por `--list` já existem no repo como oráculo anti-vacuidade.
- Chave de cache = OS + toolchain + hash do lockfile, sem `restore-keys` entre fronteiras de confiança; ações pinadas por SHA, `permissions: {}` por job, OIDC.
- Anti-padrões: required atrás de `paths-ignore`, required com `if:` que pula, `continue-on-error` em required, `retries` alto sem tracking, cache compartilhado fork×release (TanStack 2026), ações por tag com `write-all`.
- Cobertura idiomática: apenas inglês (fontes primárias GitHub/nextest/Playwright/OpenSSF/Google Testing Blog).
- `[EV]` confirmado no repo por esta sessão: 4 required checks em `dev`, `strict: true`, sem rulesets/merge queue (o brief do subagente marcou isso como `[NV]` por não ter acesso ao ALVO; reconciliado aqui).

### Frente 1 - GitHub Actions

- Path filters por job (`dorny/paths-filter@v4`, `tj-actions/changed-files`): **adapt**, com um job agregador sempre-verde que carrega o nome do required check (senão o check pulado fica "Expected" e trava o merge).
- `pull_request` para validação; `push` só em `dev`/`main`: **adopt** (corta ~metade dos runs por commit; deploys ficam no push).
- `concurrency` por PR com `cancel-in-progress` (nunca em `main`/`merge_group`; grupo deve incluir `github.workflow`): **adopt**.
- Cache (rust-cache/sccache/actions-cache/Bun): **adopt** com chave OS+toolchain+lockfile, sem segredos, ciente de escopo por branch, limite de 10 GB/repo, LRU e expiração de 7 dias.
- Reusable workflows/composite/`needs`/`timeout-minutes`/matrix sharding: **adopt seletivamente**.
- Merge queue: **adapt agora** adicionando triggers `merge_group`; **adopt** se o volume de PRs justificar (grátis em repo público).
- Larger runners: **defer** até fila/compilação dominar.
- Higiene: manter os 4 required, quarentena de flake, retenção curta de artefatos, `permissions: contents: read` por padrão, pinar actions por SHA (+ automação de update), Dependabot.
- Cobertura idiomática: inglês, pt, es, de, fr, ja, zh, ru; coreano só um artigo.

### Frente 4 - PostgreSQL e contratos DB

- `tmpfs` em `/var/lib/postgresql` + `fsync=off synchronous_commit=off full_page_writes=off` e `POSTGRES_INITDB_ARGS=--no-sync`: ganho relatado de 15–40% do tempo de DB (6,0 → 4,7 min num caso Django); só em cluster descartável.
- Manter `postgres:18` (Debian): alpine não é mais rápido e muda collation (musl ordena como C) - relevante para o H1 que peguei no #659.
- Um único `cargo test` para todos os ignorados + contagem por `--list` e soma de passed por módulo como piso: 12 processos menos; o oráculo de piso continua obrigatório.
- nextest com archive, grupos de teste (grupo de DB compartilhado serial, isolados em paralelo) e retries: opção estrutural mais forte.
- Template migrado uma vez + `CREATE DATABASE ... TEMPLATE` por teste, com auditoria de isolamento antes de `--test-threads > 1`.
- Matrix sharding: marginal a ~5 min.
- Alternativas: `sqlx::test`, testcontainers, `pg_tmp`, `pgtemp`, `postgres-test-harness` (crate jovem).
- Cobertura: consultas em inglês; fontes não-inglesas lidas em japonês, alemão e português.
