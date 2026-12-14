# Converge 226 — inventário de deploys do Coolify (append-only)

- Endpoint confirmado por sonda antes da implementação: listagem global `GET /deployments` (a rota por app retorna 404); filtro por nome no runner com `take=20`.
- Prova viva no head da branch (run 49334557418, SUCCESS): seção `== deployments ==` reproduziu a sonda direta — `Flora in_progress 0ce82324148f desde 15:33:14Z`, `Flora Web queued`, e os pushes seguintes também `queued`.
- O bug associado (`prod-deploy-queue`) é a mesma fila vista de fora: nenhum redeploy foi disparado por esta sessão.
- Pendente: CI remoto no head exato + ACR (tríade).
- Correção pós-ACR r1 (2026-12-14, verdict CORRECT com 2 lows + 1 advisory): guarda de tipos por linha no `jq` (amostra envenenada local: linhas válidas sobrevivem, rc=0), `take=20` → `take=100` (janela global antes do filtro Flora), header do workflow atualizado com databases/deployments.
- Snapshot da fila no meio do ciclo: deploy da API concluiu e a Web de produção passou a `in_progress` (commit `89a7e2f47366`); raiz ainda 200 durante o build — comportamento esperado da fila serializada.
