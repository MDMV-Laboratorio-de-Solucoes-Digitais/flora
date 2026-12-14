# Checklist — 226 coolify deployments inventory

- [x] Step novo lista só apps Flora com campos whitelist (sem message/log/segredo)
- [x] Steps existentes intactos; falha do novo step degrada com WARN
- [x] Filtro jq provado localmente com amostra sintética
- [x] `check_deploy_workflows.py` + self-test e oráculo verdes
- [x] Dispatch da branch mostra a fila ao vivo (comparável à sonda direta)
- [x] Bug `prod-deploy-queue` registrado com snapshots datados da fila
