# Plan 226 — inventário de deploys do Coolify

Base `github/dev` fresca no ato da branch. Diagnóstico do bug associado já executado (sondas read-only 2026-12-14T16:2xZ).

1. **Workflow** (`.github/workflows/coolify-inventory.yml`): terceiro step `List recent deployments (structure only)` com `curl --fail` + `jq` whitelist (nome Flora, status, commit curto, datas), `take=20`, degradação `WARN` idêntica aos steps atuais.
2. **Prova local do filtro**: amostra JSON sintética → saída TSV esperada, antes do push.
3. **Validadores**: `check_deploy_workflows.py` (+self-test) e `check_gate_integrity.py`.
4. **Prova viva**: dispatch do workflow a partir da branch (read-only) — seção de deploys comparada com a sonda direta; sondas repetidas à raiz de produção acompanham o fim da fila (302 como sinal).
5. **PR com tríade**; comentário no PR #495 da Autonoma (Forgejo) com o achado da fila para o item 1 do INBOX não disparar redeploy desnecessário.

Rollback: reverter o PR (o step some; inventário volta às duas seções atuais).
