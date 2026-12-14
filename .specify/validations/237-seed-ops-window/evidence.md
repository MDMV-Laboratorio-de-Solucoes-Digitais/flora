# Evidence — janela operacional Seed 2026-12-14 (autorização expressa do SWE)

Autorização: o SWE autorizou expressamente executar os 7 atos do checklist Seed (flip RLS, IdP, carga [EV], NC-3, B5, DNS/domínio, B3). Tokens do cofre usados **programaticamente, valores nunca lidos/impressos** (`.autonoma-devops-coolify`, `.cloudflare-autonoma-token`).

## Executado `[EV]` (2026-12-14T19:0x–19:3xZ)

| Ato | Ação | Prova |
|---|---|---|
| **B5** | `DELETE /api/v1/applications/uvykanlrkyp5dzrkktaj5bup/envs/{uuid}` para as 4 envs `FLORA_BOOTSTRAP__ADMIN_EMAIL/PASSWORD` do app Flora Web produção (build+runtime) | GET final: `REMAINING_BOOTSTRAP_KEYS: []` |
| **DNS/domínio** | Cloudflare: zone `mdmv.com.br` (token com acesso confirmado), registro `A` `flora.mdmv.com.br` criado espelhando o A de `flora.mdmv.qzz.io`, `proxied:true`; DNS resolvido; Coolify: `PATCH /applications/{web}/applications` com `domains` string contendo os dois URLs (o campo `fqdn` sozinho é rejeitado pela API) | `CREATE success: True`, `POST_RECORDS: 1 ['A']`; `getent hosts` OK; `fqdn=https://flora.mdmv.qzz.io,https://flora.mdmv.com.br`; `https://flora.mdmv.com.br/` **200** com `<title>Flora Workspace…`, 2× `href="https://flora.mdmv.qzz.io/login"`; `https://flora.mdmv.qzz.io/` **302 → /login**; health 200 |
| Redeploy para aplicar Traefik | `gh workflow run docker-frontend.yml --ref main -f deploy=true` (run 49370563049 SUCCESS) + `POST /applications/{web}/restart` | Fila Coolify: API `in_progress` → Web `in_progress` → Web `in_progress/queued` → `.com.br` 503 → 200; qzz oscilou 503 durante a transição e voltou a 302; app `running:healthy` com ambos os domínios |

Nota: nenhum deploy manual duplicado foi disparado depois que a fila ficou visível; o restart único entrou na fila e foi aguardado.

## Não executado — bloqueio físico/credencial, não autorização

| Ato | Bloqueio observado `[EV]` | Comando/passo exato para o SWE |
|---|---|---|
| Flip RLS | Coolify API **sem** `/databases/{uuid}/{execute,query,console}` (404 em GET e POST), sem `/applications/{uuid}/command`, sem `/servers/{id}/exec` (404); nenhuma chave SSH/host no cofre; Docker local é outro host (`fedora`, containers `floraaudit012-*`) | No terminal do host/serviço dos bancos reset: `psql -U postgres -d postgres -v app_password='<SENHA>' -f scripts/db/bootstrap_tenant_roles.sql` em **ambos**; depois trocar `DATABASE_URL` → `flora_app` e adding `FLORA_DATABASE__MIGRATION_URL` privilegiada nas 2 APIs; **nunca** subir `FLORA_BOOTSTRAP__ADMIN_*`. Canary meu (staging) antes de produção |
| NC-3 | Pull GHCR negado até com token local (`docker manifest inspect …:production` → `denied`; `docker pull` → `denied`); não há acesso ao host para validar credencial de pull; apps seguem Git-source | No host Coolify: `docker pull ghcr.io/mdmv-laboratorio-de-solucoes-digitais/flora-{api,web}:production`; se 401, configurar credencial de registry; só então trocar os 4 apps para a imagem GHCR |
| IdP Zitadel | Nenhum dotfile/secret `zitadel`/`oidc` no cofre (varredura por nomes); GitHub Secrets só `COOLIFY_*`/`FLORA_LOAD_TOKEN`/`FLORA_BRANCH_PROTECTION_TOKEN`; ADR-0008 difere Zitadel com gates de reentrada | Provisionar instância/app confidencial (PKCE S256), redirect `https://flora-staging-web.mdmv.qzz.io/callback`, post-logout `/`; depositar `FLORA_OIDC__ISSUER_URL/CLIENT_ID/CLIENT_SECRET` no vault; então eu verifico discovery + callback |
| Carga `[EV]` | Coolify API sem `/applications/{uuid}/stats` (404); sem acesso ao host para `docker stats`; staging p95 oscilou 200→983ms no mesmo dia | `docker stats --no-stream` no staging anexado à atestação de caps; host estável; então re-disparo `load-staging.yml` e rotulo `[EV]` |
| B3 | Pré-condição deliberada: agregador `if: always()` entra **após** flip+canário verdes; flip não executado | Após flip/canary: PR do agregador + troca do contexto required via `FLORA_BRANCH_PROTECTION_TOKEN` (segredo só em runner) |

Rollback do executado: DNS ← remover registro `flora.mdmv.com.br` na zona `mdmv.com.br`; domínio ← `PATCH domains` só com `https://flora.mdmv.qzz.io`; B5 ← recriar envs apenas se necessário (bootstrap pela tela é o caminho correto).
