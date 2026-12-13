# Capacidades reais — onde o build do Flora acontece

Pergunta decisória desta axis: o build atual acontece nos runners do GitHub Actions
(build + push de imagem) ou no servidor Coolify (build a partir do git no webhook)?

Método: apenas leitura dos arquivos versionados listados ao final. Nenhuma consulta
ao vivo ao Coolify ou ao GitHub foi feita nesta axis; tudo que depende dessa
configuração externa está marcado como `[NV]`. Este arquivo registra evidência,
sem decidir viabilidade ou opções.

## Resumo evidencial

- Nos workflows versionados, os quatro deploys fazem `docker/build-push-action` com
  `push: true` para o GHCR **no job do GitHub Actions, antes** do passo de webhook
  ao Coolify — ex.: API staging em `.github/workflows/docker-staging.yml:59` a
  `.github/workflows/docker-staging.yml:76`.
- O webhook a seguir é um `curl -X POST` sem corpo, sem imagem e sem SHA no comando:
  `.github/workflows/docker-staging.yml:74` a `.github/workflows/docker-staging.yml:76`.
- O que o Coolify faz depois de receber esse POST (puxar a imagem GHCR recém-pushada
  vs. rebuildar do git) **não está determinável a partir do repo** — depende da
  configuração do app no Coolify, fora do repo: `[NV]`.
- O runbook versionado contém registros datados que tensionam o quadro: apps descritos
  como de origem Git em 2026-11-23 (`docs/governance/deploy-coolify-cloudflare.md:43`,
  `docs/governance/deploy-coolify-cloudflare.md:49`,
  `docs/governance/deploy-coolify-cloudflare.md:55`,
  `docs/governance/deploy-coolify-cloudflare.md:61`) e "builds Rust no servidor de
  30–50 min" registrados em 2026-12-06 (`docs/governance/deploy-coolify-cloudflare.md:143`).

## Mapa dos quatro workflows de deploy

| Workflow | Trigger `push` | Job guard | Runner | Contexto / arquivo | Plataforma | Tags GHCR | Webhook (nome do secret) |
|---|---|---|---|---|---|---|---|
| `.github/workflows/docker-staging.yml` (API staging) | `dev` (`.github/workflows/docker-staging.yml:7` a `:11`) | `refs/heads/dev` (`.github/workflows/docker-staging.yml:30`) | `ubuntu-24.04-arm` (`.github/workflows/docker-staging.yml:31`) | `context: .` (`.github/workflows/docker-staging.yml:62`) | `linux/arm64` (`.github/workflows/docker-staging.yml:63`) | `flora:staging` + `flora:${{ github.sha }}` (`.github/workflows/docker-staging.yml:66` a `:67`) | `COOLIFY_STAGING_API_DEPLOY_WEBHOOK` (`.github/workflows/docker-staging.yml:33`) |
| `.github/workflows/docker-staging-web.yml` (web staging) | `dev` (`.github/workflows/docker-staging-web.yml:7` a `:11`) | `refs/heads/dev` (`.github/workflows/docker-staging-web.yml:30`) | `ubuntu-24.04-arm` (`.github/workflows/docker-staging-web.yml:31`) | `context: apps/frontend`, `file: apps/frontend/Dockerfile` (`.github/workflows/docker-staging-web.yml:62` a `:63`) | `linux/arm64` (`.github/workflows/docker-staging-web.yml:64`) | `flora-web:staging` + `flora-web:${{ github.sha }}` (`.github/workflows/docker-staging-web.yml:67` a `:68`) | `COOLIFY_STAGING_WEB_DEPLOY_WEBHOOK` (`.github/workflows/docker-staging-web.yml:33`) |
| `.github/workflows/docker-production-api.yml` (API produção) | `main` (`.github/workflows/docker-production-api.yml:7` a `:10`) | `refs/heads/main` (`.github/workflows/docker-production-api.yml:30`) | `ubuntu-24.04-arm` (`.github/workflows/docker-production-api.yml:31`) | `context: .` (`.github/workflows/docker-production-api.yml:62`) | `linux/arm64` (`.github/workflows/docker-production-api.yml:63`) | `flora:production` + `flora:${{ github.sha }}` (`.github/workflows/docker-production-api.yml:66` a `:67`) | `COOLIFY_PRODUCTION_API_DEPLOY_WEBHOOK` (`.github/workflows/docker-production-api.yml:33`) |
| `.github/workflows/docker-frontend.yml` (web produção) | `main` (`.github/workflows/docker-frontend.yml:7` a `:10`) | `refs/heads/main` (`.github/workflows/docker-frontend.yml:30`) | `ubuntu-24.04-arm` (`.github/workflows/docker-frontend.yml:31`) | `context: apps/frontend`, `file: apps/frontend/Dockerfile` (`.github/workflows/docker-frontend.yml:62` a `:63`) | `linux/arm64` (`.github/workflows/docker-frontend.yml:64`) | `flora-web:production` + `flora-web:${{ github.sha }}` (`.github/workflows/docker-frontend.yml:67` a `:68`) | `COOLIFY_FRONTEND_DEPLOY_WEBHOOK` (`.github/workflows/docker-frontend.yml:33`) |

Observações factuais sobre o mapa:

- Os quatro títulos de workflow nomeiam o fluxo "GHCR -> Coolify":
  `.github/workflows/docker-staging.yml:1`, `.github/workflows/docker-staging-web.yml:1`,
  `.github/workflows/docker-production-api.yml:1`,
  `.github/workflows/docker-frontend.yml:1`.
- Cada workflow tem exatamente um valor em `platforms:` (`linux/arm64`) e roda em
  runner `ubuntu-24.04-arm`; nenhum segundo valor de plataforma aparece nos blocos
  `with:` dos passos de build (`.github/workflows/docker-staging.yml:61` a `:67`,
  `.github/workflows/docker-frontend.yml:61` a `:68`).
- Os quatro têm `workflow_dispatch` com input `deploy` (boolean, default `true`)
  como backup manual: `.github/workflows/docker-staging.yml:11` a `:17` (mesmo bloco
  nos demais, ex.: `.github/workflows/docker-frontend.yml:11` a `:17`).
- Os quatro declaram `cancel-in-progress: false` no grupo de concorrência:
  `.github/workflows/docker-staging.yml:19` a `:21`.
- Os quatro declaram permissões `contents: read`, `checks: read` e
  `packages: write`: `.github/workflows/docker-staging.yml:23` a `:26`.
- O runbook declara o mesmo contrato (branch → staging/produção, tags de ambiente +
  SHA, um webhook por app, sem tag `:latest`) e atribui a validação a
  `scripts/ci/check_deploy_workflows.py`:
  `docs/governance/deploy-coolify-cloudflare.md:7` a `docs/governance/deploy-coolify-cloudflare.md:20`.
- A tabela `SPEC` em `scripts/ci/check_deploy_workflows.py:32` a
  `scripts/ci/check_deploy_workflows.py:58` fixa, por arquivo, branch, tag, secret de
  webhook e ambiente — o validador confere presença da tag, ausência de `:latest` e
  `packages: write` para o push ao GHCR (`scripts/ci/check_deploy_workflows.py:172` a
  `scripts/ci/check_deploy_workflows.py:191`).

## Linha do tempo de um run de deploy (passo a passo, igual nos quatro)

1. **Trigger** — `push` na branch do ambiente (`dev` ou `main`, conforme mapa acima),
   ou `workflow_dispatch` manual; o guard de job rejeita ref diferente da guardada
   (`.github/workflows/docker-staging.yml:30`).
2. **Checkout completo** — `actions/checkout@v4` com `fetch-depth: 0`:
   `.github/workflows/docker-staging.yml:35` a `:37`.
3. **Gate-proof (mesmo SHA/tree)** — antes de login no GHCR, build e webhook,
   o comentário do passo fixa a ordem obrigatória
   (`.github/workflows/docker-staging.yml:39` a `:40`) e o comando é
   `python3 scripts/ci/check_gate_proof.py --sha "$GITHUB_SHA" --repo "$GITHUB_REPOSITORY" --event "$GITHUB_EVENT_NAME" --wait-seconds 1800`
   (`.github/workflows/docker-staging.yml:41` a `:44`; linha idêntica nos outros três,
   ex.: `.github/workflows/docker-frontend.yml:41` a `:44`).
4. **Fail-closed sem webhook** — se evento é `push` ou `inputs.deploy` e
   `DEPLOY_WEBHOOK` está vazio, o job sai com erro antes do build:
   `.github/workflows/docker-staging.yml:46` a `:50`.
5. **Login no GHCR** — `docker/login-action@v3` em `ghcr.io` com `GITHUB_TOKEN`:
   `.github/workflows/docker-staging.yml:52` a `:57`.
6. **Build + push no runner** — `docker/build-push-action@v6` com `push: true` e as
   tags do mapa: `.github/workflows/docker-staging.yml:59` a `:67` (API) e
   `.github/workflows/docker-staging-web.yml:59` a `:68` (web).
7. **Webhook ao Coolify** — `curl --fail -X POST "$WEBHOOK_URL"` com
   `Authorization: Bearer $API_TOKEN`, timeout de 30 s, **sem corpo nem imagem/SHA
   no comando**: `.github/workflows/docker-staging.yml:69` a `:76` (web):
   `.github/workflows/docker-staging-web.yml:70` a `:77`.
   O passo só roda quando `github.event_name == 'push' || inputs.deploy`
   (`.github/workflows/docker-staging.yml:70`); o runbook registra que
   `-f deploy=false` em dispatch manual publica a imagem sem acionar o Coolify e que,
   em `push`, o deploy sempre acontece (`docs/governance/deploy-coolify-cloudflare.md:18` a
   `docs/governance/deploy-coolify-cloudflare.md:19`).

O validador de contrato reforça essa ordem: a lista `PROOF_BEFORE` exige o verificador
antes do guard fail-closed, do login GHCR, do build e do webhook
(`scripts/ci/check_deploy_workflows.py:81` a `scripts/ci/check_deploy_workflows.py:86`,
aplicada em `scripts/ci/check_deploy_workflows.py:193` a
`scripts/ci/check_deploy_workflows.py:205`), e o próprio verificador tem uma guarda
estática equivalente (`scripts/ci/check_gate_proof.py:406` a
`scripts/ci/check_gate_proof.py:423`).

## Gate proof: quem publica, quem consome

- Quem publica (último passo de cada job; falha acima = nenhuma prova):
  - `rust-build` publica `gate-proof/<tree>/rust-build` via API de statuses, com
    `statuses: write` no job: `.github/workflows/rust.yml:117` a `:119` e
    `.github/workflows/rust.yml:170` a `:187`.
  - `db-tests` publica `gate-proof/<tree>/db-tests`
    (`.github/workflows/rust.yml:288` a `:305`).
  - `frontend-build` (em `ci.yml`) publica `gate-proof/<tree>/frontend-build`
    (`.github/workflows/ci.yml:70` a `:87`, permissões em `.github/workflows/ci.yml:21` a `:23`).
  - `dependency-review` é `if: github.event_name == 'pull_request'`
    (`.github/workflows/rust.yml:322` a `:323`) e seu próprio passo registra que a
    prova é N/A em push (`.github/workflows/rust.yml:338` a `:356`).
- Quem consome: os quatro workflows de deploy chamam `check_gate_proof.py` no passo 3
  acima. O verificador declara ser fail-closed e esperar as provas por até
  `--wait-seconds` com polling (`scripts/ci/check_gate_proof.py:2` a
  `scripts/ci/check_gate_proof.py:14`); em eventos de push/dispatch manual, os jobs
  exigidos são `frontend-build`, `rust-build` e `db-tests` — `dependency-review` é
  excluído por ser PR-only (`scripts/ci/check_gate_proof.py:48` a
  `scripts/ci/check_gate_proof.py:54` e `scripts/ci/check_gate_proof.py:83` a
  `scripts/ci/check_gate_proof.py:87`).
- A linha canônica do verificador (incluindo `--wait-seconds 1800`) está pinada no
  validador de deploy (`scripts/ci/check_deploy_workflows.py:65` a
  `scripts/ci/check_deploy_workflows.py:72`).

## O que os Dockerfiles compilam (de dentro do build da imagem)

- API (raiz): stage builder `rust:1.98.1-slim` faz `COPY . .` e
  `cargo build --release -p flora-api`; o stage final copia o binário para
  `debian:trixie-slim` (`Dockerfile:1` a `Dockerfile:11`).
- Web (`apps/frontend/Dockerfile`): stage builder `node:22-alpine` faz `npm ci` e
  `npm run build`; o stage final copia `build/`, `node_modules/` e `package.json`
  (`apps/frontend/Dockerfile:1` a `apps/frontend/Dockerfile:17`).
- Ou seja: a compilação (Rust e frontend) está **dentro** do `docker build` — onde
  quer que esse build rode, ele recompila a partir do contexto-fonte enviado, e
  nenhum dos dois Dockerfiles baixa artefato pré-compilado de outro lugar
  (`Dockerfile:4` a `Dockerfile:5`; `apps/frontend/Dockerfile:3` a
  `apps/frontend/Dockerfile:6`).

## O que o Coolify recebe (lado do repo)

- Uma URL de webhook por app, guardada em secret do GitHub (nomes no mapa acima);
  o runbook documenta o formato
  `https://coolify.mdmv.qzz.io/api/v1/deploy?uuid=<uuid>&force=false`, um por app,
  com autorização Bearer via `COOLIFY_API_TOKEN`, e afirma que nenhum valor de secret
  é registrado no repo (`docs/governance/deploy-coolify-cloudflare.md:33` a
  `docs/governance/deploy-coolify-cloudflare.md:35`).
- Os UUIDs dos quatro apps estão listados no runbook como identificadores públicos:
  `docs/governance/deploy-coolify-cloudflare.md:39`.
- O `curl` de cada workflow não envia tag de imagem, SHA nem referência git — só o
  POST e o header Bearer (`.github/workflows/docker-staging.yml:74` a `:76` e
  equivalentes nos outros três). A associação app ↔ (imagem | repositório git) está,
  portanto, na configuração do app no Coolify, fora do repo: `[NV]`.
- `force=false` é o valor das URLs documentadas
  (`docs/governance/deploy-coolify-cloudflare.md:35`); um redeploy manual com
  `force=true` via API também está registrado em operação datada
  (`docs/governance/deploy-coolify-cloudflare.md:143`). A semântica de `force` na
  versão instalada do Coolify não é definida em nenhum arquivo do repo: `[NV]`.
- `scripts/deploy/check_endpoints.py` é apenas preflight pós-deploy read-only
  (sondas HTTP em web/API, sem ler segredos) — não dispara deploy nem build:
  `scripts/deploy/check_endpoints.py:2` a `scripts/deploy/check_endpoints.py:7`.

## Registros datados no runbook que tensionam a leitura "só GHCR"

Estes trechos são evidência histórica datada, não descrição da config viva:

- O título do runbook nomeia a cadeia "GitHub → GHCR → Coolify → Cloudflare"
  (`docs/governance/deploy-coolify-cloudflare.md:1`).
- §3 (configuração aplicada em 2026-11-23) descreve os apps do Coolify como de
  origem Git: API staging "Origem: Git `dev`" (`docs/governance/deploy-coolify-cloudflare.md:43`);
  web staging "Git `dev`, `base_directory=/apps/frontend`,
  `dockerfile_location=/Dockerfile`" (`docs/governance/deploy-coolify-cloudflare.md:49`);
  API produção "Git `main`" (`docs/governance/deploy-coolify-cloudflare.md:55`);
  web produção "Git `main`" (`docs/governance/deploy-coolify-cloudflare.md:61`).
- O primeiro build da web de staging falhou por duplicação de caminho do Dockerfile
  no Coolify e foi corrigido para caminho relativo ao `base_directory`
  (`docs/governance/deploy-coolify-cloudflare.md:51`) — registro de build executado
  naquela data a partir da configuração do app.
- §11 (2026-12-06) registra fila de deployments lenta com "builds Rust no servidor de
  30–50 min" e que o webhook com `force=false` só foi usado "quando a imagem muda"
  (`docs/governance/deploy-coolify-cloudflare.md:143`).
- A nota de correção de 2026-11-26 (§10) trata só de gatilhos (push automático +
  dispatch manual) e não redefine onde o build acontece no Coolify
  (`docs/governance/deploy-coolify-cloudflare.md:125` a `docs/governance/deploy-coolify-cloudflare.md:131`).
- O rollback documentado é "reapontar o app no Coolify para o deployment anterior
  bem-sucedido" (`docs/governance/deploy-coolify-cloudflare.md:93`) — registra que o
  Coolify mantém lista de deployments, sem dizer a fonte de cada um.

## [NV] — requer configuração/estado fora do repo

- Tipo de fonte de cada app no Coolify hoje (imagem Docker do GHCR vs. repositório
  git + Dockerfile), por UUID de `docs/governance/deploy-coolify-cloudflare.md:39`: `[NV]`.
- Tag/digest que cada app referencia (ambiente mutável `:staging`/`:production` vs.
  SHA imutável `:${{ github.sha }}` publicada pelos workflows) e se ela é a mesma
  tag que o workflow acabou de pushar: `[NV]`.
- Semântica de `force=false`/`force=true` na versão instalada do Coolify (pull vs.
  rebuild vs. no-op) e se deploys recentes executaram `docker build` no servidor —
  só logs de deployment do Coolify confirmam: `[NV]`.
- Presença e valores atuais dos secrets no GitHub (o runbook afirma presença após
  2026-11-23, `docs/governance/deploy-coolify-cloudflare.md:33`; valores nunca no
  repo, `docs/governance/deploy-coolify-cloudflare.md:35`): `[NV]` nesta axis.
- Sucesso recente dos runs e dos pushes ao GHCR (nenhuma API foi consultada aqui):
  `[NV]`.
- Existência atual de auto-deploy/polling de git nos apps do Coolify: `[NV]`
  (um registro de 2026-11-23 afirma que o GitHub não tinha hooks configurados,
  `docs/governance/deploy-coolify-cloudflare.md:116` — datado, não atual).

## Candidate claims (com proveniência)

| # | Claim | Proveniência | Natureza |
|---|---|---|---|
| C1 | Os workflows versionados buildam e pusham imagens GHCR no runner do GitHub Actions antes de qualquer webhook. | `.github/workflows/docker-staging.yml:59` a `:67`; `.github/workflows/docker-frontend.yml:59` a `:68`; ordem dos passos em `.github/workflows/docker-staging.yml:41` a `:76` | Evidência versionada (arquivo lido) |
| C2 | O build é single-arch `linux/arm64` em runner ARM nativo (`ubuntu-24.04-arm`), um único valor de `platforms:` por workflow. | `.github/workflows/docker-staging.yml:31`, `:63`; `.github/workflows/docker-frontend.yml:31`, `:64` | Evidência versionada |
| C3 | Nenhum deploy publica imagem sem gate proof do mesmo SHA/tree: o passo de verificação precede login, build e webhook, com espera de 1800 s. | `.github/workflows/docker-staging.yml:39` a `:44`; `scripts/ci/check_deploy_workflows.py:81` a `:86`; `scripts/ci/check_gate_proof.py:2` a `:14` | Evidência versionada |
| C4 | As provas para push/manual são `frontend-build`, `rust-build` e `db-tests` (exclui `dependency-review`, PR-only). | `scripts/ci/check_gate_proof.py:48` a `:54`, `:83` a `:87`; `.github/workflows/rust.yml:322` a `:323`; `.github/workflows/rust.yml:170` a `:187`; `.github/workflows/ci.yml:70` a `:87` | Evidência versionada |
| C5 | O webhook ao Coolify é um POST sem corpo, sem tag de imagem e sem SHA; só URL secreta por app + Bearer. | `.github/workflows/docker-staging.yml:69` a `:76`; formato de URL em `docs/governance/deploy-coolify-cloudflare.md:35` | Evidência versionada |
| C6 | O fluxo foi desenhado/nomeado como GHCR → Coolify (imagem publicada pelo CI consumida pelo Coolify). | Títulos `.github/workflows/docker-staging.yml:1` (e equivalentes); `docs/governance/deploy-coolify-cloudflare.md:1`; tags em `.github/workflows/docker-staging.yml:66` a `:67` | Evidência versionada (intenção declarada) |
| C7 | Em 2026-11-23 os apps do Coolify estavam configurados com origem Git (`dev`/`main`, `base_directory`/`dockerfile_location` na web). | `docs/governance/deploy-coolify-cloudflare.md:43`, `:49`, `:55`, `:61`; falha de caminho em `:51` | Registro datado no runbook |
| C8 | Em 2026-12-06 foram observados "builds Rust no servidor de 30–50 min" na fila do Coolify, e `force=false` foi usado "apenas quando a imagem muda". | `docs/governance/deploy-coolify-cloudflare.md:143` | Registro datado no runbook |
| C9 | A configuração viva de cada app no Coolify (fonte imagem vs. git, tag/digest, semântica de `force`) não é determinável a partir do repo. | Ausência de campo imagem/SHA no webhook (C5) + nenhuma config do Coolify nos arquivos inspecionados; UUIDs externos em `docs/governance/deploy-coolify-cloudflare.md:39` | `[NV]` |

## Arquivos inspecionados

- `.github/workflows/docker-staging.yml`, `.github/workflows/docker-production-api.yml`,
  `.github/workflows/docker-staging-web.yml`, `.github/workflows/docker-frontend.yml`
- `.github/workflows/rust.yml` (passos de gate proof) e, para completar a cadeia de
  consumo, o job `frontend-build` em `.github/workflows/ci.yml:16` a `:87`
- `Dockerfile` (raiz) e `apps/frontend/Dockerfile`
- `docs/governance/deploy-coolify-cloudflare.md`
- `scripts/deploy/check_endpoints.py` (único arquivo em `scripts/deploy/`)
- Suporte direto ao gate proof: `scripts/ci/check_gate_proof.py` e
  `scripts/ci/check_deploy_workflows.py`
