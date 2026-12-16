# Runbook — deploy Flora Workspace (GitHub → GHCR → Coolify → Cloudflare)

**Data:** 2026-11-23 · **Atualizado:** 2026-11-26 (PR #440 em `github/dev`) · **Política vigente:** ADR-0003 mantém merge determinístico; o deploy é **automático por push/merge** — `dev`→staging, `main`→produção — com `workflow_dispatch` como backup manual. A política manual-only registrada em 2026-11-23 está **superada**; §7–§9 permanecem como registro histórico e a correção datada está no final deste runbook. A configuração de apps, segredos e DNS foi aplicada em 2026-11-23 com as credenciais disponíveis; o resultado das validações ao vivo está na §7.

## 1. Matriz de ambientes

| Ambiente | Branch de origem | API FQDN | Web FQDN | Tags GHCR | Workflow GitHub Actions | Webhook secreto |
|---|---|---|---|---|---|---|
| Staging | `dev` | `https://flora-staging.mdmv.qzz.io` | `https://flora-staging-web.mdmv.qzz.io` | `flora:staging`, `flora-web:staging` + `:${{ github.sha }}` | `docker-staging.yml`, `docker-staging-web.yml` | `COOLIFY_STAGING_API_DEPLOY_WEBHOOK`, `COOLIFY_STAGING_WEB_DEPLOY_WEBHOOK` |
| Produção | `main` | `https://flora-api.mdmv.qzz.io` | `https://flora.mdmv.qzz.io` | `flora:production`, `flora-web:production` + `:${{ github.sha }}` | `docker-production-api.yml`, `docker-frontend.yml` | `COOLIFY_PRODUCTION_API_DEPLOY_WEBHOOK`, `COOLIFY_FRONTEND_DEPLOY_WEBHOOK` |

Regras do contrato versionado (validadas por `scripts/ci/check_deploy_workflows.py`):

- `push` em `dev` (staging) ou `main` (produção) e `workflow_dispatch` (backup manual) são os únicos gatilhos; `pull_request`/`schedule`/`workflow_run`/`repository_dispatch` reprovam o gate.
- Job guard: `refs/heads/dev` nos workflows de staging, `refs/heads/main` nos de produção. Dispatch desde a branch errada é ignorado pelo job.
- Cada workflow usa **um** webhook secreto; webhooks de staging e produção nunca são reutilizados.
- `cancel-in-progress: false` — um deploy em andamento nunca é cancelado.
- Se `deploy=true` (padrão) e o segredo do webhook não existe, o job falha antes do build: um run nunca termina verde sem ter deployado. Use `-f deploy=false` apenas para publicar a imagem sem acionar o Coolify.
- Em eventos `push`, o deploy ao Coolify sempre acontece; `-f deploy=false` só se aplica ao disparo manual por `workflow_dispatch`.
- Nenhuma tag `:latest`; sempre tag de ambiente + SHA imutável.

Gatilho automático: push/merge em `dev` (staging) ou `main` (produção). Os comandos abaixo são o backup manual por `workflow_dispatch`:

```bash
gh workflow run 'Build & Deploy Flora API — Staging (GHCR -> Coolify)' --ref dev -f deploy=true
gh workflow run 'Build & Deploy Flora Web — Staging (GHCR -> Coolify)' --ref dev -f deploy=true
gh workflow run 'Build & Deploy Flora API — Production (GHCR -> Coolify)' --ref main -f deploy=true
gh workflow run 'Build & Deploy Flora Web — Production (GHCR -> Coolify)' --ref main -f deploy=true
```

## 2. Segredos do GitHub (nomes apenas)

Presentes em `MDMV-Laboratorio-de-Solucoes-Digitais/flora` após 2026-11-23: `COOLIFY_API_TOKEN`, `COOLIFY_FRONTEND_DEPLOY_WEBHOOK`, `COOLIFY_PRODUCTION_API_DEPLOY_WEBHOOK`, `COOLIFY_STAGING_API_DEPLOY_WEBHOOK`, `COOLIFY_STAGING_WEB_DEPLOY_WEBHOOK`, `FLORA_BRANCH_PROTECTION_TOKEN`, `FORGEJO_TOKEN`, `FORGEJO_USER`.

Os três novos webhooks foram provisionados como URLs de deploy do Coolify no formato `https://coolify.mdmv.qzz.io/api/v1/deploy?uuid=<uuid>&force=false`, uma por app. Nenhum valor é registrado neste repositório; a autorização do disparo continua sendo o Bearer `COOLIFY_API_TOKEN`.

## 3. Coolify — configuração por app

> **Atualização 2026-12-16 (NC-3: troca de fonte no painel concluída pelo operador; rotação dos webhooks ainda pendente).** Os quatro apps Flora agora são **Docker Image (pull-only)** do GHCR: `build_pack=dockerimage`, imagens `ghcr.io/.../flora{,-web}` com tags `production`/`staging`, pacotes GHCR **públicos** (manifest anônimo HTTP 200), limites de **4 GiB / 2 CPU** por app aplicados e verificados (`docker stats` `/4GiB` e tela Resource Limits do painel com CPU 2; o `docker inspect` registrado é o anterior à mudança, `Memory=0/NanoCpus=0`) e a env do web de staging configurada. Evidência: runs `coolify-inventory` 49541066482/49520155503, PRs #968 (inventário) e #976 (probe 16), ledger da sessão `orch-20261215T1210-seed-restante`. A tabela de auditoria abaixo é o **snapshot histórico de 2026-12-13** (mantida append-only para trilha; não reflete mais a fonte dos apps). Nota operacional: enquanto os webhooks de deploy não forem rotacionados para os UUIDs atuais, o deploy automático por push falha com 404 e a atualização dos containers é feita por **Redeploy no painel**; o probe de startup exige hoje **16** funções `SECURITY DEFINER` (as 14 originais + 2 de escrita OIDC do #976), listadas em `flora-api/src/main.rs` e `scripts/db/bootstrap_tenant_roles.sql`.

UUIDs (identificadores, não segredos) **atuais** (lidos do inventário read-only em 2026-12-15/16; os apps foram recriados com fonte GHCR e ganharam novos identificadores): API produção `dpkk7a7rdlkymgqwjg7ztmum`, API staging `mzrnn8wkittt52vkdaefx1ra`, web produção `fznetwduiscfv40nydcxo0ca`, web staging `kjblv2kiaojfw8jb4ni4k7ph`. Os UUIDs antigos (`9q3wuuwkur2kl27py0si785n`, `bkmc2irzasaopemcprvajiin`, `uvykanlrkyp5dzrkktaj5bup`, `vww7nxjbnrly3mjsdueyajjw`) permanecem aqui só como referência histórica: webhooks de deploy que ainda os embutem respondem **HTTP 404** (observado nos runs de 2026-12-15) e precisam de rotação.

### Staging — API (`Flora - Staging`) `[SUPERSEDIDO 2026-12-16: hoje Docker Image GHCR pull-only — ver atualização acima]`

- Origem: Git `dev`; porta 3000. Healthcheck **habilitado**: `GET /health`, intervalo 10 s, timeout 5 s, 5 tentativas.
- Env agora presentes: `FLORA_APP__ENV=staging`, `FLORA_APP__BASE_URL=https://flora-staging.mdmv.qzz.io`, `FLORA_APP__CORS_ORIGINS=["https://flora-staging-web.mdmv.qzz.io"]`, `FLORA_APP__JWT_SECRET` (valor gerado no cofre local, não registrado; rotacionar se desejar), `DATABASE_URL` (staging).
- Zero state: `GET /api/v1/bootstrap/status` → `{"available":true}` e zero organizações não-sistema.

### Staging — Web (app criada `Flora Web - Staging`) `[SUPERSEDIDO 2026-12-16: hoje Docker Image GHCR pull-only]`

- Git `dev`, `base_directory=/apps/frontend`, `dockerfile_location=/Dockerfile`, porta 3000, auto-deploy desligado, healthcheck **habilitado** em `/config.js`.
- Env: `FLORA_API_BASE_URL=https://flora-staging.mdmv.qzz.io`.
- O primeiro build falhou por duplicação de caminho (`/apps/frontend/apps/frontend/Dockerfile`); corrigido para `/Dockerfile` relativo ao `base_directory` e redeploy disparado.

### Produção — API (`Flora`) `[SUPERSEDIDO 2026-12-16: hoje Docker Image GHCR pull-only]`

- Git `main`, healthcheck **habilitado** em `/health` (antes: desabilitado com path `/`).
- Env intacta: `FLORA_APP__ENV=production`, `FLORA_APP__BASE_URL=https://flora-api.mdmv.qzz.io`, `FLORA_APP__CORS_ORIGINS=["https://flora.mdmv.qzz.io"]`, JWT/DB de produção.
- Variáveis temporárias `FLORA_BOOTSTRAP__ADMIN_EMAIL`/`ADMIN_PASSWORD` **removidas** e API redeployada em 2026-11-23 (ADR-0007 fechado).

### Produção — Web (`Flora Web`) `[SUPERSEDIDO 2026-12-16: hoje Docker Image GHCR pull-only]`

- Git `main` (promovido de `dev` em 2026-11-23), healthcheck **habilitado** em `/config.js`; env `FLORA_API_BASE_URL=https://flora-api.mdmv.qzz.io`; app `running:healthy`. Deployment anterior preservado para rollback.

### Auditoria pull-only (spec 215, NC-3 — auditada via API em 2026-12-13; completar colunas pelo painel)

> **Supersessão (2026-12-16): a tabela, o parágrafo abaixo e a regra de decisão descrevem o estado de 2026-12-13 (Git-source). Os 4 apps já são pull-only do GHCR (atualização no topo da §3); este bloco fica como trilha histórica append-only.**

Os workflows buildam e publicam imagens no GHCR (tags de ambiente + SHA) **antes** do webhook; o que cada app executa ao recebê-lo (pull da imagem vs. rebuild do Git no servidor) depende desta configuração, que vive só no Coolify. Auditoria executada via API em 2026-12-13 (run do workflow `coolify-inventory`): os quatro apps Flora estão Git-source — não afirmar economia de build no servidor enquanto a reconfiguração pull-only não for feita e verificada.

| App (UUID) | Fonte no snapshot 2026-11-23 | Fonte auditada (data) | Tag/digest referenciada | `force` no webhook | Pull GHCR OK? | Build no log do deploy? |
|---|---|---|---|---|---|---|
| API produção (`9q3wuuwkur2kl27py0si785n`) | Git `main` | **Git** (`git_repository` presente; `docker_registry_image_name` ausente) — 2026-12-13 | `[NV]` (não exposto pela projeção) | `[NV]` | n/a — Git-source não puxa imagem | `[NV]` |
| API staging (`bkmc2irzasaopemcprvajiin`) | Git `dev` | **Git** (idem) — 2026-12-13 | `[NV]` | `[NV]` | n/a — Git-source | `[NV]` |
| Web produção (`uvykanlrkyp5dzrkktaj5bup`) | Git `main` | **Git** (idem) — 2026-12-13 | `[NV]` | `[NV]` | n/a — Git-source | `[NV]` |
| Web staging (`vww7nxjbnrly3mjsdueyajjw`) | Git `dev` | **Git** (idem) — 2026-12-13 | `[NV]` | `[NV]` | n/a — Git-source | `[NV]` |

> **Supersessão (2026-12-16): este parágrafo e a regra de decisão abaixo descrevem o estado de 2026-12-13 (Git-source). Os 4 apps já são pull-only do GHCR (ver atualização no topo da §3); a tabela e a regra ficam como trilha histórica append-only.**

**Auditoria executada em 2026-12-13** via workflow `coolify-inventory.yml` (dispatch manual, run 49177810527, SUCCESS): a API do Coolify foi consultada de dentro do GitHub Actions (token só no env do runner; saída filtrada por `jq` a campos de estrutura). Os quatro apps Flora (`Flora`, `Flora - Staging`, `Flora Web`, `Flora Web - Staging`) estão `running:healthy` e configurados como **Git-source** — ou seja, ao receber o webhook, o Coolify reconstrói do Git no servidor em vez de puxar a imagem GHCR publicada pelo workflow. Pela regra de decisão da spec 215, eles devem ser reconfigurados para a imagem GHCR (tag de ambiente) **depois** de validar a credencial de pull no host; até lá, não há economia de build no servidor a declarar. Serviços de banco `flora-prod-db-reset` e `flora-staging-db-reset` constam `running:healthy` (serviços reset presentes e saudáveis, preparados para o flip). Colunas tag/digest, `force` e log de build seguem `[NV]` — a projeção do inventário não as expõe; preencher pelo painel/log quando reconfigurar.

Regra de decisão (spec 215, opção pull-only): qualquer app ainda Git-source deve ser reconfigurada para a imagem GHCR publicada pelo workflow correspondente (tag de ambiente), **depois** de validar a credencial de pull no host — o precedente de 2026-11-20 (`401` no pull do GHCR privado) é o motivo da fallback para build via Git e não pode se repetir como surpresa. Rollback de qualquer troca: voltar a origem Git registrada acima. Registros datados de builds Rust no servidor (30–50 min, 2026-12-06) devem ser substituídos por esta auditoria com data.

## 4. Cloudflare — DNS e CORS

Zona `mdmv.qzz.io`. Registro criado: `flora-staging-web.mdmv.qzz.io` é CNAME proxied para `flora-staging.mdmv.qzz.io`; resolução confirmada por DNS-over-HTTPS (`172.67.192.193`). O OCI `flora-staging-web.mdmv.qzz.io` aponta para a app web de staging; CORS é aplicado pela API Flora (`FLORA_APP__CORS_ORIGINS`), não pelo Cloudflare.

Manter `flora-api` e `flora-staging` em origens separadas da web; confirmar que o preflight retorna `access-control-allow-origin` exatamente igual à origem (sem `*`). Não copiar dados de produção para staging.

### Domínio público da landing — `flora.mdmv.com.br` (spec 225, ato do operador)

A landing pública passa a viver no domínio da marca e a raiz do host interno vira login direto (comportamento no código: `hooks.server.ts` + `$lib/hostRouting` — em `*.mdmv.qzz.io` a raiz responde `302` para `/login`; em `flora.mdmv.com.br` serve a landing e os CTAs "Entrar" apontam para `https://flora.mdmv.qzz.io/login`). O código não cria o domínio; falta o ato no painel/DNS:

1. **DNS** (provedor do `mdmv.com.br`, fora da zona `mdmv.qzz.io`): criar `flora.mdmv.com.br` apontando para o host Coolify (A/AAAA ou CNAME conforme o provedor). Em 2026-12-13 o nome **não resolvia** `[EV]` (assess `landing-flora-mdmv-com-br`, NC-1 `[NV]`).
   > **Correção append-only (2026-12-16): os passos 1–2 foram executados em 2026-12-14** — `flora.mdmv.com.br` resolve e responde 200 com a landing, e o domínio já está no app web de produção (`https://flora.mdmv.qzz.io` segue 302 para `/login`; evidência nas sondas da sessão e no ROADMAP/OBJETIVO do Flora). O registro de 2026-12-13 abaixo fica como histórico.
2. **Coolify**: no app **Flora Web** (produção), adicionar `https://flora.mdmv.com.br` como domínio adicional; o Traefik emite o certificado quando o DNS resolver.
3. **Verificação**: `curl -I https://flora.mdmv.com.br/` → 200 com a landing; `curl -I https://flora.mdmv.qzz.io/` → `302` para `/login`; login OIDC/local em qzz.io inalterado (origem de callback não muda).

Rollback: remover o domínio adicional no painel (a landing volta a ser alcançada só pelo qzz.io, cuja raiz segue em redirect enquanto o código estiver no ar — reverter a spec 225 restaura a raiz antiga).

## 5. Verificação determinística

```bash
cd /home/luis/development/MDMV/projetos/flora
python3 scripts/ci/check_deploy_workflows.py
python3 scripts/ci/check_deploy_workflows.py --self-test
python3 scripts/ci/check_gate_integrity.py
python3 scripts/deploy/check_endpoints.py --self-test
FLORA_WEB_URL=https://flora.mdmv.qzz.io FLORA_API_URL=https://flora-api.mdmv.qzz.io \
  python3 scripts/deploy/check_endpoints.py
FLORA_WEB_URL=https://flora-staging-web.mdmv.qzz.io FLORA_API_URL=https://flora-staging.mdmv.qzz.io \
  python3 scripts/deploy/check_endpoints.py
```

## 6. Itens humanos — situação

| Item | Situação |
|---|---|
| Zero state do staging | **Concluído:** `bootstrap/status.available=true` após isolar o DB e redeployar a API. |
| Variáveis temporárias de recuperação em produção | **Concluído:** quatro entradas `FLORA_BOOTSTRAP__*` removidas e API redeployada. |
| Promoção `dev→main` da web de produção | **Concluído no Coolify:** app `Flora Web` em `main`, deploy `finished`, `running:healthy`. Nenhum merge git foi feito. |
| Decidir se CD continua manual ou passa a ser automático | **Resolvido (2026-11-26, PR #440 em `github/dev`):** CD automático por push/merge (`dev`→staging, `main`→produção), `workflow_dispatch` como backup. Registro histórico de 2026-11-23: decisão em aberto e runbook mantinha o fluxo manual (ADR-0003). |
| Revisão do First Seed/roteiro completo no staging | **Em aberto pelo SE:** zero state confirmado; cenários do roteiro seguem execução humana. |

Rollback: reapontar o app no Coolify para o deployment anterior bem-sucedido, sem force-push e sem desativar gates.

## 7. Configuração executada em 2026-11-23

- Healthchecks habilitados em `Flora`, `Flora - Staging` e `Flora Web`. Nas duas apps web, após falha do healthcheck HTTP (imagem `node:22-alpine` sem `curl`; `wget` não conectava), host/porta explícitos `127.0.0.1:3000`, intervalo 15 s, timeout 5 s, 10 tentativas e start period 60 s.
- App `Flora Web - Staging` criada, com env de API e healthcheck; caminho do Dockerfile corrigido após falha do primeiro build.
- Env de staging definida no app da API (ENV/BASE_URL/CORS/JWT).
- Três segredos de webhook criados no GitHub; DNS `flora-staging-web` criado no Cloudflare.
- Deploys de staging (API e web) disparados via Coolify; status final e verificação de endpoints registrados abaixo.

**Status final:** deploys de produção e staging concluídos; zero state de staging atingido (`available:true`); produção com `available:false` (instalação consolidada, esperado). Todas as matrizes de endpoints estão verdes.

## 8. Resultado da verificação ao vivo (final, 2026-11-23)

| Ambiente | `check_endpoints.py` | `bootstrap/status` | Coolify |
|---|---|---|---|
| Produção | `ok=true` — 7 sondas 200, CORS `https://flora.mdmv.qzz.io` | `{"available":false}` | API e web `running:healthy`, ambas em `main` |
| Staging | `ok=true` — 7 sondas 200, CORS `https://flora-staging-web.mdmv.qzz.io` | `{"available":true}` | API e web `running`/`running:healthy`, ambas em `dev` |

## 9. Ações Tier 4 executadas nesta sessão (autorização explícita)

- **Isolamento de DB:** a API de staging apontava para o mesmo database de produção (`mdmv_core`). `DATABASE_URL` foi repontado para o database isolado `flora-staging-db` (`/flora_staging`); a entrada duplicada que apontava para produção foi removida. Após redeploy, `bootstrap/status` passou a `available:true`.
- **Produção:** as quatro variáveis `FLORA_BOOTSTRAP__ADMIN_EMAIL`/`ADMIN_PASSWORD` foram removidas da API e a API foi redeployada. A app `Flora Web` foi promovida de `dev` para `main` e redeployada; deployment anterior `qmqbepulw7bjwysru6hy9svb` mantido para rollback.
- **Rotação de segredo:** os dois `manual_webhook_secret_github` que apareceram em saída de ferramenta foram rotacionados nas apps de API; o GitHub não possui hooks configurados (`0`), então não houve reconciliação externa.
- **Ressalva:** o healthcheck da API de staging está habilitado, mas o container atual ainda não foi recriado após essa habilitação; o status do Coolify aparece `running:unknown` até o próximo deploy, embora `/health` responda 200.

Nenhum merge, force-push ou alteração de branch protection foi executado. Nenhum valor de segredo foi registrado em arquivo, chat ou log.

---

## 10. Nota de correção datada — 2026-11-26

As seções §7, §8 e §9 são **registro histórico de 2026-11-23** e descrevem fielmente o que foi feito naquela data, sob a política manual-only então vigente (ADR-0003). Essa política foi **superada pelo PR #440 em `github/dev`**: o deploy passou a ser automático por push/merge — `dev`→staging e `main`→produção — com `workflow_dispatch` mantido apenas como backup manual.

Efeitos práticos da política vigente:

- `docker-staging.yml` e `docker-staging-web.yml`: `on.push.branches: dev`, job guard `refs/heads/dev`.
- `docker-production-api.yml` e `docker-frontend.yml`: `on.push.branches: main`, job guard `refs/heads/main`.
- O validador `scripts/ci/check_deploy_workflows.py` exige o gatilho de `push` **e** o backup `workflow_dispatch`, rejeita outros gatilhos, exige webhook distinto por app, `cancel-in-progress: false` e fail-closed quando o segredo de webhook falta.

As afirmações sobre gatilhos e sobre a decisão em aberto escritas em 2026-11-23 nas seções acima não representam mais a política vigente; foram preservadas apenas como evidência datada. Nenhum valor de segredo foi registrado — apenas os nomes.

---

## 11. Reset operacional dos dois ambientes — 2026-12-06

Registro corrente (supera os envs de §3 para staging/produção). Operador afirmou que a produção nunca foi usada de fato; ambos os ambientes foram resetados para zero state e re-bootstrapados na mesma data, via API do Coolify (token local, valores nunca impressos):

- **Bancos novos (vazios), antigos preservados para rollback:** staging → serviço `flora-staging-db-reset` (`9iqgqon4jsyhjggpsicz0bpf`, `postgres:18-alpine`, database `postgres`); produção → serviço `flora-prod-db-reset` (`vvb5hs2ac9zttfd5oxti24qj`, idem). Os serviços antigos (`flora-staging-db` `znxdowqoaac3p6lvwlrmxeke` db `flora_staging`; `mdmv-core` `z12hgotuqgjiqq1sg4tc91e7` db `mdmv_core`) continuam de pé e intactos — rollback é repontar `DATABASE_URL` e redeployar.
- **Env:** `DATABASE_URL` repontada nos dois apps API (normal + preview) e `FLORA_APP__TRUSTED_PROXY_HOPS=1` presente nos dois apps (produção já tinha; staging ganhou nesta data). App web inalterada.
- **Lição operacional:** `restart` de aplicação **não** aplica env nova (recria sem regenerar a config); mudança de env exige redeploy — o endpoint que funcionou foi `POST /api/v1/deploy?uuid=<app>&force=true` (Bearer) ou o `workflow_dispatch` do GitHub com webhook `force=false` apenas quando a imagem muda. A fila de deployments do Coolify estava lenta nesta data (builds Rust no servidor de 30–50 min; `restart_only` travou e foi cancelado via `POST /deployments/{uuid}/cancel`).
- **Bootstrap refeito:** após o zero state (`available:true` confirmado ao vivo nos dois), First Seed executado nos dois ambientes (201; credenciais entregues ao operador fora do repo — nenhuma senha registrada aqui). Verificação final: `check_endpoints.py ok=true` nos dois pares web/API e login local do admin criado retornando 200.
- **Observação pendente de validação:** a cadeia real atrás de Cloudflare + Traefik pode anexar mais de um entry ao `X-Forwarded-For`; `hops=1` foi o valor definido pelo operador para os dois ambientes. Se os logs de sessão mostrarem bucket presa ao IP do proxy compartilhado, ajustar para 2 (troca de env + redeploy, sem código).
