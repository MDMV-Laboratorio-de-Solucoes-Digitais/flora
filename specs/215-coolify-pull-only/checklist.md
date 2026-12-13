# Checklist — 215 Coolify pull-only guarantee

- [ ] Runbook com tabela de auditoria por app (NC-3) e instrução ao operador
- [ ] 4 workflows com `cache-from`/`cache-to` registry; tags/gate-proof/webhook inalterados
- [ ] `check_deploy_workflows.py` + `--self-test` PASS sem afrouxar regra
- [ ] Dockerfiles com cache mounts; artefato final idêntico (COPY de saída ajustado para fora do mount)
- [ ] Prova de cache local: 2 builds consecutivos, 2º reutiliza (tempos na evidência)
- [ ] `check_gate_integrity.py` PASS (pisos inalterados, 15/168)
- [ ] Nenhuma config do Coolify/segredo/ambiente tocado neste ciclo
