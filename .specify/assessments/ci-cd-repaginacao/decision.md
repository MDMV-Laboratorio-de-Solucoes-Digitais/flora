# Decision - CI/CD repaginado (flora)

**Veredito: go (escopo ADAPT).** Não "repaginar do zero": a arquitetura de confiança atual é um ativo comprovado (4 required checks, oráculo dinâmico de pisos, anti-vacuidade, validadores de deploy, `strict`). O que está errado é a **execução** ao redor dela. Reescrever a estrutura seria risco alto com ganho marginal baixo.

## Decisões por item

| Item | Decisão | Justificativa (fonte) |
|---|---|---|
| Repaginar CI/CD do zero | **ADAPT** (não REPLACE) | Estrutura atual codifica lições de confiabilidade; reescrita não é necessária para os ganhos |
| `push` só em `dev`/`main` + `pull_request` + `merge_group` | **ADOPT** | Corta ~metade dos runs por commit (Frente 1) |
| `concurrency` por PR com `cancel-in-progress` (nunca main/merge_group) | **ADOPT** | GitHub docs via Frente 1 |
| Path filters em nível de job + job agregador required | **ADAPT** | Filtro no workflow required deixa check "Expected" e trava PR (Frentes 1 e 6) |
| e2e fora do caminho crítico (UI-only no PR; completo em merge_group/nightly) | **ADAPT** | e2e é advisory e o job mais longo (~9m); mantém sinal onde importa |
| Reutilizar artefato de build no e2e | **ADOPT** | Remove segundo build Vite/API (Frente 3) |
| `Swatinem/rust-cache` + `CARGO_INCREMENTAL=0` + perfil CI | **ADOPT** | Ganhos relatados de 20m→3–5m warm; 15–20% por incremental off (Frente 2) |
| `cargo-nextest` (+ doctests via `cargo test --doc`) | **ADOPT** | 1,37–3,38× na execução (Frente 2) |
| Remover `cargo build` duplicado antes de test | **ADOPT** | Clippy/test já compilam |
| Cache Bun + ESLint `--cache` + `svelte-check --incremental` | **ADOPT** | Frente 3 (16,8s→3,1s no check, etc.) |
| Postgres em tmpfs + durabilidade off + `initdb --no-sync` | **ADOPT** | 15–40% do tempo de DB, cluster descartável (Frente 4) |
| Um processo para os 129 contratos DB (ou nextest groups), preservando pisos por módulo | **ADAPT** | 12 processos a menos; exige manter oráculo anti-vacuidade (Frentes 2/4) |
| Merge queue | **DEFER** (autorização SE; preparar `merge_group` já) | Muda proteção de branch = Tier 4; benefício quando volume de PRs crescer |
| Runners larger/Depot/Blacksmith/Namespace | **DEFER** | Claims de fornecedor `[NV]`; medir fila/compilação antes |
| `sccache` | **DEFER** | Só depois de medir hit rate do rust-cache |
| mold/lld | **DEFER** | lld já é default em x86_64; medir se linking domina |
| Sharding das legs DB | **DEFER** | Marginal a ~5 min; multiplica setup |
| Test Impact Analysis (Launchable/Datadog) em required | **REJECT** | Probabilístico; risco de falso verde |
| Nx/Turborepo/Bazel/Pants/Moon | **REJECT** (para este repo) | Custo desproporcional para 1 workspace + 1 frontend |
| Cache de browsers do Playwright | **AVOID** | Docs do Playwright não recomendam cachear browsers |
| `continue-on-error` em required / path-filter no workflow required / remover required checks | **REJECT** | Furo determinístico no gate (Frente 6) |
| Forgejo Actions runner duplicando CI no mirror | **DEFER** | Mirror é read-only; duplicaria manutenção |
| Dagger | **DEFER** | Overhead de container/SDK sem necessidade medida |
| Earthly | **AVOID** | Cloud encerrado em 2025 |
| BuildJet | **REJECT** | Encerrado em 2026 |
| Renovate (com Forgejo) + Dependabot security | **ADAPT** | Grouping e suporte ao mirror; manter Dependabot para advisories |
| Política de flake (nextest retries + `flaky-result=fail`, Playwright retries/trace) | **ADOPT** | Frente 6 |

## Priorização de implementação (próximos ciclos)

1. Higiene de disparo + concorrência (maior ganho, risco ~zero).
2. Cache Rust/Bun/ESLint + incremental off + remover build duplicado.
3. tmpfs/durabilidade do Postgres.
4. nextest + consolidação das legs DB preservando pisos.
5. Path filters por job + agregador required.
6. Reuso de artefato no e2e / saída do caminho crítico.
7. Merge queue (após autorização SE).
8. Medir e reavaliar sccache/mold/runners.

## Autorizações necessárias (Tier 4)

- Adotar merge queue ou mudar required checks/proteção de branch → **SE**.
- Runners pagos → **SE** (dinheiro).

Todo o restante pode ser implementado autonomamente em ciclos com evidência (medir antes/depois), sem tocar no conjunto required.

## Baseline para medir

`[EV]` 2026-12-08: Rust CI PR ~7–9 min; `db-tests` ~4m40; `e2e-browser` ~9m22; `rust-build` ~4m16; frontend ~1 min. Ganho é `[NV]` até o depois ser medido.
