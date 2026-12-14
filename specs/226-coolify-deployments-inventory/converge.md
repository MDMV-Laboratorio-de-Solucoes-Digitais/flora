# Converge 226 — inventário de deploys do Coolify (append-only)

- Endpoint confirmado por sonda antes da implementação: listagem global `GET /deployments` (a rota por app retorna 404); filtro por nome no runner com `take=20`.
- Prova viva no head da branch (run 49334557418, SUCCESS): seção `== deployments ==` reproduziu a sonda direta — `Flora in_progress 0ce82324148f desde 15:33:14Z`, `Flora Web queued`, e os pushes seguintes também `queued`.
- O bug associado (`prod-deploy-queue`) é a mesma fila vista de fora: nenhum redeploy foi disparado por esta sessão.
- Pendente: CI remoto no head exato + ACR (tríade).
