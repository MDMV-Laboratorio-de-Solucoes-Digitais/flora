# Bug — inventário Coolify insuficiente para provar NC-3 (2026-12-15)

## Sintoma (observado)

- Run `49462187062` (dispatch `docker-staging-web.yml`, 2026-12-15T04:20Z):
  build+push da imagem OK, webhook de deploy do Coolify retornou **HTTP 404**
  (`curl --fail`, exit 22).
- Inventário `coolify-inventory.yml` (runs `49462003781`, `49462367878`):
  mostra os 4 apps `(GHCR)` `running:healthy` com fonte
  `ghcr.io/.../flora{,-web}`, mas **não** imprime `uuid`, `build_pack`,
  `docker_registry_image_tag` nem envs — impossível decidir entre
  "UUID de webhook antigo" vs "tag errada" vs "endpoint mudou" sem abrir o painel.
- Lista global de deployments (`take=100`) veio **vazia** para Flora —
  janela global não prova ausência de deployment por app.
- Bônus diagnosticado no mesmo dia: `https://flora-staging-web.mdmv.qzz.io/config.js`
  serve `"apiBaseUrl":"http://localhost:3000"` (fallback do entrypoint) —
  `FLORA_API_BASE_URL` ausente no app web de staging `[EV]` por curl anônimo.

## Comportamento preservado (declarado antes do fix)

- Workflow continua **manual-only, read-only**, `permissions: contents: read`,
  token só no env do runner; nenhuma seção existente muda de endpoint
  (applications/services/databases/deployments globais intactos).
- Nenhum valor de env/segredo passa a ser impresso: a seção nova seleciona
  somente `.key` via jq (nomes de variáveis não são segredo).
- Falha de endpoint novo degrada para `WARN` na seção/app — nunca derruba o
  inventário inteiro nem altera estado no Coolify.

## Hipóteses em aberto (o fix as torna decidíveis)

1. Webhook 404 = segredo `COOLIFY_*_DEPLOY_WEBHOOK` com UUID de app recriado `[INF]`.
2. Tag de imagem ausente/divergente nos apps `(GHCR)` `[NV]` até o inventário novo rodar.
3. Deployments por app existem mas fora da janela global `take=100` `[INF]`.
