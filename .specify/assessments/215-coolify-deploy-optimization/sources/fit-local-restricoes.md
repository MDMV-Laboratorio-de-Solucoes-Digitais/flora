# Fit local / restrições — custo de um build from-scratch e onde ele aterraria

- **Eixo**: 215-coolify-deploy-optimization (read-only; evidência apenas, sem decisões)
- **HEAD inspecionado**: `7fe13a9c38` (2026-12-12)
- **Pergunta**: quanto custa (CPU/RAM/tempo) um build Flora do zero e onde esse custo
  cairia executado no host Coolify vs nos runners GitHub?
- **Método**: leitura de `Dockerfile`, `apps/frontend/Dockerfile`, `docker-compose.yml`,
  `.github/workflows/{rust,ci}.yml` e dos 4 `docker-*.yml` de deploy, `Cargo.toml` raiz
  (raiz em `7fe13a9c38`), lockfiles, `.dockerignore`, runbook
  `docs/governance/deploy-coolify-cloudflare.md` e
  `docs/research/mdmv-multiagent/infra-observabilidade-flora.md` (INF-08/INF-10).
  Contagens de lockfile/fonte medidas por shell nesta sessão (ver §5).

## 1. O que um build from-scratch contém — API (Rust)

- `[EV]` Etapa builder única e sem cache montado: `Dockerfile:1`
  `FROM rust:1.98.1-slim AS builder`; `:3` instala `pkg-config libssl-dev`;
  `:4` `COPY . .`; `:5` `RUN cargo build --release -p flora-api`. Runtime é
  `debian:trixie-slim` e copia só o binário (`:7-9`). Não há camada separada de
  dependências (ex.: `Cargo.toml`/`Cargo.lock` antes do fonte) — qualquer mudança
  no contexto invalida a camada do `cargo build` (estrutura do arquivo).
- `[EV]` Perfil release pesado por construção: `Cargo.toml:105-110` —
  `strip=true`, `lto="thin"`, `codegen-units=1`, `opt-level=3`, `panic="abort"`.
  `[INF]` `opt-level=3` + LTO + unidade de código única concentram trabalho de
  codegen/link em poucas unidades grandes e seriais, o que qualitativamente eleva
  tempo e pico de RAM da etapa final frente a um build `dev`/`ci`
  (`Cargo.toml:95-103`: `opt-level=0`, `incremental=true`).
- `[EV]` Grafo compilado pelo binário: `flora-api/Cargo.toml` declara
  `flora-core` + `flora-messaging` + `flora-search` como dependências internas do
  binário `flora-api`; o workspace tem 5 membros (`Cargo.toml:26-32`, incluindo
  `flora-tests`, fora deste binário). `[NV]` tempo/RAM de pico deste
  `cargo build --release` — nenhum número medido no repo (ver §4).
- `[EV]` `.dockerignore` (raiz) exclui `target/`, `debug/`, `release/` **e
  `Cargo.lock`** do contexto. `[INF]` portanto cada build Docker resolve/baixa o
  grafo de crates do zero dentro do builder (sem artefatos reutilizados e sem o
  lockfile commitado no contexto); o `Cargo.lock` do repo (433 pacotes, §5) é a
  referência de tamanho do grafo, não um insumo reproduzível confirmado do build.

## 2. O que um build from-scratch contém — frontend (SvelteKit)

- `[EV]` `apps/frontend/Dockerfile:1-6`: `node:22-alpine`, `COPY package*.json`,
  `RUN npm ci`, `COPY . .`, `RUN npm run build` (`vite build`,
  `apps/frontend/package.json` scripts). Há ordenação por camadas
  manifestos→`npm ci`→fontes, mas nenhum `--mount=type=cache` (busca sem
  ocorrências nos dois Dockerfiles).
- `[EV]` Runtime copia `build/`, `node_modules/` e `package.json`
  (`apps/frontend/Dockerfile:11-13`) — o custo de `npm ci` entra na imagem, não
  só no builder.
- `[EV]` `.dockerignore` do frontend exclui `node_modules/`, `build/`,
  `.svelte-kit/` — build parte sem `node_modules` prévio no contexto.
- `[NV]` duração e pico de RAM de `npm ci` + `vite build` — sem medição no repo;
  `timeout-minutes: 20` do job `frontend-build` é teto, não duração (§4).

## 3. Onde o custo aterraria — evidência nos arquivos do repo

### 3a. Caminho versionado atual (GitHub → GHCR → webhook Coolify)

- `[EV]` Os 4 workflows `docker-{staging,production-api,staging-web,frontend}.yml`
  são simétricos (diff só de branch/tag/webhook): buildam no runner
  `runs-on: ubuntu-24.04-arm` via `docker/build-push-action@v6`
  (`platforms: linux/arm64`, `push: true` para GHCR `:production`/`:staging` +
  `:${{ github.sha }}`), e só depois disparam o webhook do Coolify
  (`curl --max-time 30 -X POST`, ex. `docker-production-api.yml:31,59-76`).
  Nesse caminho, `[INF]` o custo de compilação não toca o host Coolify; o host
  recebe apenas pull da imagem + execução dos jobs do job de deploy.
- `[EV]` `docs/governance/deploy-coolify-cloudflare.md:1` intitula o fluxo
  "GitHub → GHCR → Coolify → Cloudflare"; `:35` registra webhooks
  `.../api/v1/deploy?uuid=<uuid>&force=false`, um por app.
- `[NV]` se as apps Coolify ao vivo estão configuradas para *pull* da imagem
  GHCR (webhook só rearranca) ou para *build from Git* — a config das apps vive
  fora do repo (intake NC-3); o repo não prova o comportamento ao vivo do Coolify
  diante do webhook `force=false`.

### 3b. Evidência histórica de build no servidor Coolify

- `[EV]` `docs/governance/deploy-coolify-cloudflare.md:143` (§11, 2026-12-06):
  "builds Rust no servidor de 30–50 min" e fila de deployments lenta na data;
  `restart_only` travou e foi cancelado via API. É a **única duração medida** de
  build Rust no repo — refere-se ao servidor (host) em 2026-12-06, não a runner.
- `[EV]` `STATE.md:1450` (registro 095): após GHCR privado retornar 401 no pull,
  "o build passou a ser feito pelo Coolify direto do Git" (app `Flora Web`,
  `build_pack=dockerfile`, `base_directory=/apps/frontend`).
- `[EV]` `OBJETIVO.md:495` (auditoria 2026-12-12): falhas recentes de CI/CD
  "concentradas nos workflows de deploy Coolify (build arm64)" — sem duração/RAM.
- `[EV]` `docs/research/mdmv-multiagent/infra-observabilidade-flora.md:34`
  (INF-08): requisito oficial do Coolify citado como 2 CPU/2 GB/10 GB (roda em
  1 core/512 MB, não recomendado); issue #9489 registrou 40–45% de um core com
  picos de 90–100% em 2 vCPU/4 GB. `:36` (INF-10) registra a tese de tirar
  compilações Rust pesadas de "2 OCPUs" via GH Actions + GHCR.
  `[NV]` a classe real do host Coolify atual (vCPU/RAM/disco e workloads
  co-residentes) — nenhum arquivo do repo a declara (intake NC-1).

### 3c. Leituras das duas evidências

- `[INF]` Se a app Coolify ao vivo for *source build* (§3b), um deploy paga na
  íntegra o §1+§2 no host que também serve as apps — dois apps por ambiente
  (API + web) e `cancel-in-progress: false` nos 4 workflows de deploy
  (`.github/workflows/docker-production-api.yml:19-21` e pares) significam filas
  que não se cancelam, com builds potencialmente contemporâneos no mesmo host.
- `[INF]` Se for *pull* (§3a), o mesmo custo recai nos runners
  `ubuntu-24.04-arm` e o host paga só pull/run — mas o gargalo observado pelo
  operador (intake: origem `[NEEDS CLARIFICATION: NC-2]`) não tem assinatura
  (CPU×RAM×IO, duração) registrada no repo para discriminar os dois casos.

## 4. Tetos e limites declarados no repo (não são medições)

| Fonte | Valor | Natureza |
|---|---|---|
| `.github/workflows/rust.yml:115` `rust-build` | `timeout-minutes: 45` | teto do job inteiro (fmt+clippy+deny+`cargo build --workspace`+`cargo test --workspace`, `:150-161`), não do build Docker |
| `.github/workflows/rust.yml:191` `db-tests` | `timeout-minutes: 45` | teto (inclui 15 legs de contrato) |
| `.github/workflows/rust.yml:364` `e2e-browser` | `timeout-minutes: 30` | teto, advisory |
| `.github/workflows/ci.yml:18` `frontend-build` | `timeout-minutes: 20` | teto (check+lint+2 projetos de teste+`bun run build`) |
| 4× `docker-*.yml` | sem `timeout-minutes` | teto não declarado no arquivo `[NV]` |
| `docker-compose.yml:30-32` postgres | `mem_limit: 1g`, `cpus: "1.00"` | guardrail de runtime p/ host ~2 vCPU/4 GB |
| `docker-compose.yml:57-58` valkey | `mem_limit: 384m`, `cpus: "0.50"` | runtime, perfil `realtime` |
| `docker-compose.yml:81-82` meilisearch | `mem_limit: 768m`, `cpus: "0.75"` | runtime, perfil `search`; `:70-71` `MEILI_MAX_INDEXING_THREADS:"1"` |
| `specs/016-seed-vps-operability/spec.md:9`, `scripts/load/README.md:30` | alvo Seed ~2 vCPU/4 GB | perfil-alvo do produto; carga real `[NV]` (exige host externo) |

- `[EV]` Os `mem_limit`/`cpus` do compose cobrem serviços de runtime locais
  (postgres/valkey/meilisearch); **nenhum limite de CPU/RAM é declarado para os
  builders Docker** em `Dockerfile`, `apps/frontend/Dockerfile` ou nos
  `docker-*.yml` (busca por `mem_limit|cpus|CARGO_BUILD_JOBS` sem ocorrências
  neles).
- `[NV]` especificação (vCPU/RAM) dos runners `ubuntu-latest` e
  `ubuntu-24.04-arm` — não consta nos arquivos do repo; qualquer número de
  "cabe folgado no runner" é `[NV]`.
- `[NV]` picos de RAM de `rustc`/`cargo build --release` e de `vite build` em
  qualquer dos dois alvos — nenhuma medição versionada foi encontrada.

## 5. Peso qualitativo estimado a partir dos insumos versionados

Medido por shell sobre `7fe13a9c38` (2026-12-12):

- **Rust**: `Cargo.lock` com **433** pacotes `[[package]]` (4571 linhas, 107,1 KB);
  4 crates de produto (`flora-core`, `flora-api`, `flora-messaging`,
  `flora-search`), 105 arquivos `.rs`, ≈26,2 mil linhas em `src/` desses crates.
  `[INF]` grafo de dependências de centenas de crates, compilado em modo
  release `opt-level=3`/`lto="thin"`/`codegen-units=1` — classe "build pesado"
  compatível com a única duração medida no repo (30–50 min no servidor,
  §3b); duração em runner GitHub `[NV]`.
- **Frontend**: 3 dependências de produção + 30 `devDependencies`
  (`apps/frontend/package.json`); `package-lock.json` com **318** pacotes
  (4927 linhas, 148,8 KB), `bun.lock` 689 linhas/74,7 KB; ≈14,1 mil linhas em
  `src/` (`.svelte`/`.ts`). `[INF]` `npm ci` instala centenas de pacotes e o
  `vite build` roda sobre esse grafo — classe "build médio", sem duração/RAM
  medidas `[NV]`.

## 6. Inventário de cache (o que existe e o que não existe)

| Mecanismo | Onde | Evidência |
|---|---|---|
| `Swatinem/rust-cache@v2` | só `rust.yml` (jobs `rust-build`, `db-tests`, `e2e-browser`) | `rust.yml:146-149,242-245,406-409`; `shared-key` próprias (`flora-rust-build` etc.), `save-if: refs/heads/main` — **não** usado nos `docker-*.yml` |
| `actions/cache` (Bun) | `ci.yml:37-42`, `rust.yml:411-416` | chave por hash de `bun.lock` |
| `actions/cache` (Playwright) | `ci.yml:57-63`, `rust.yml:426-432` | chave por hash dos lockfiles |
| `cache-from`/`cache-to` (registry/gha) no `build-push-action` | **ausente** nos 4 `docker-*.yml` | leitura integral; busca sem ocorrências |
| BuildKit `--mount=type=cache` (cargo/npm) | **ausente** nos 2 Dockerfiles | busca sem ocorrências |
| `sccache`/`RUSTC_WRAPPER` | **ausente** em workflows/Dockerfiles | busca sem ocorrências |
| Cache de camadas Docker entre runs de deploy | `[NV]` | sem exportação (`cache-to`) nos workflows, um build frio por run é a leitura dos arquivos; persistência local do builder do Coolify, se source-build, não é descrita no repo |

- `[INF]` Consequência estrutural para o caminho GHCR: cada push a
  `dev`/`main` recompila a imagem do zero no runner (sem cache de camadas nem de
  artefatos Rust exportado), pagando download de crates (o lockfile nem entra no
  contexto, §1) + compilação completa; para um source-build no Coolify, o mesmo
  se aplicaria no host a cada deploy, salvo cache local do builder — `[NV]`.
