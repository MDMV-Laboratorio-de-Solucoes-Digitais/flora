# Checklist — 226 coolify deployments inventory

- [ ] Step novo lista só apps Flora com campos whitelist (sem message/log/segredo)
- [ ] Steps existentes intactos; falha do novo step degrada com WARN
- [ ] Filtro jq provado localmente com amostra sintética
- [ ] `check_deploy_workflows.py` + self-test e oráculo verdes
- [ ] Dispatch da branch mostra a fila ao vivo (comparável à sonda direta)
- [ ] Bug `prod-deploy-queue` registrado com snapshots datados da fila
