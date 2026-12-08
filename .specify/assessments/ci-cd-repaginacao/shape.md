# Shape - CI/CD repaginado (flora)

## Forma recomendada: otimização estrutural incremental (ADAPT), não reescrita

Manter a arquitetura de confiança atual (4 required checks, oráculo de pisos, validadores de deploy, proteção `strict`) e mudar a **execução** ao redor dela.

### 1. Modelo de disparo

```yaml
on:
  pull_request:            # validação (todos os branches)
  push:
    branches: [dev, main]  # deploy/mirror; sem push em feature branch
  merge_group:             # preparação para merge queue (trigger já pronto)
```

`concurrency: { group: "${{ github.workflow }}-${{ github.ref }}", cancel-in-progress: ${{ github.event_name == 'pull_request' }} }` (nunca cancelar `main`/`merge_group`).

### 2. Grafo de jobs (rust.yml)

```
changes (dorny/paths-filter) ──┬─> rust-build (required, sempre executa; steps pesados condicionais)
                               ├─> db-tests   (required, sempre executa; steps DB condicionais)
                               ├─> e2e-browser (advisory; só UI no PR; completo em merge_group/nightly)
                               └─> supply-chain-vet (advisory; só se Cargo.lock mudou)
frontend-build (ci.yml, required, job-level skip com agregador) ─┐
dependency-review (required em PR) ─────────────────────────────┴─> gate (agregador required)
```

- `rust-build`: fmt + clippy + deny + nextest (unit/integração) + gate integrity + deploy-contract; **sem `cargo build` separado** (clippy/test já compilam).
- `db-tests`: Postgres em tmpfs (`fsync=off`, `synchronous_commit=off`, `full_page_writes=off`, `initdb --no-sync`), um único processo com pisos por módulo preservados (ou nextest com grupos).
- `e2e-browser`: reutiliza artefato de build; no PR só quando `apps/frontend/**` ou `flora-api/**` mudam; completo em `merge_group`/nightly.
- `changes`/agregador sempre verdes carregam o nome do required check quando o trabalho real é pulado (evita "Expected").

### 3. Cache e build

- `Swatinem/rust-cache` com `shared-key` comum e `save-if` em main.
- `CARGO_INCREMENTAL=0`; perfil CI `debug = "line-tables-only"`.
- Cache do Bun (`~/.bun/install/cache`), ESLint `--cache --cache-strategy content`, `svelte-check --incremental`.
- nextest para execução; doctests seguem `cargo test --doc`.

### 4. Merge queue

Preparar `merge_group` agora; **adotar a fila** só com autorização SE (muda proteção). Benefício: manter `strict` sem rebase manual e sem re-runs em cascata.

### 5. Política de flake

nextest `retries = 1–2` + `flaky-result = "fail"`; Playwright `retries: 2` em CI, `trace: on-first-retry`, `failOnFlakyTests` no nightly; quarentena com dono e validade.

### 6. Segurança

Actions pinadas por SHA (+ automação de update), `permissions` mínimas por job, cache sem segredos, sem `pull_request_target` inseguro.

## Alternativas descartadas

- **Reescrita total do zero** (REPLACE): alto risco e baixo ganho marginal; a estrutura atual já codifica lições de confiabilidade (pisos dinâmicos, anti-vacuidade, contrato de deploy).
- Monorepo build systems (Nx/Bazel): custo de plumbing desproporcional.
- TIA probabilístico em required: risco de falso verde.
- Runners pagos/self-hosted: sem medição que justifique.

## Métricas de acompanhamento

Duração por job/step, fila até início, taxa de flake por teste, minutos totais por PR e por push em `dev`, cache hit rate.
