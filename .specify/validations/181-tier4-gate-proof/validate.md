# Validate - 181 Tier 4, fatia 1 (R4)

**Data**: 2026-12-08 · **HEAD local**: `c75e413071b3bddf50d28856bf3f626bfdc270b1` (base) / worktree `chore/181-ci-tier4`
**Veredito**: **aprovado no escopo local** (gates determinísticos e self-tests). Não é aprovação de PR, merge, tag, release, deploy nem promoção `dev→main`.

## Parecer

A fatia `T4-181a` foi implementada nos sete arquivos permitidos: os quatro required jobs publicam `gate-proof/<tree>/<job>` como status não-required somente no último passo (após sucesso), os quatro deploy workflows executam o verificador com checkout completo antes de login/build/webhook, e o validador de deploy passou a exigir a linha canônica com quatro mutações nomeadas no self-test. Nenhum agregador `if: always()`, pool de cache, proteção, contexto required, secret, deploy ou promoção foi alterado.

Os gates locais passaram no head examinado; detalhes e saídas em `evidence.md`. Estado de CI remoto, statuses reais e comportamento de deploy permanecem `[NV]`.

## Rastreabilidade

| Regra do plano | Evidência | Resultado |
|---|---|---|
| 1 — publicar status não-required após sucesso com `statuses: write` | leitura de `ci.yml`/`rust.yml`; parse YAML; `check_gate_integrity.py` | `[EV]` estático; publicação ao vivo `[NV]` |
| 2 — verificador com `fetch-depth: 0`, árvore de `GITHUB_SHA`, statuses + check-runs, N/A para `dependency-review` em push, SHA/tree/prova/ordem divergentes ⇒ exit 1 | `check_gate_proof.py --self-test`; quatro deploys com linha canônica | `[EV]` local; chamada ao vivo à API `[NV]` |
| 3 — quatro deploys executam o verificador antes de login/build/webhook, com `checks: read` | `check_deploy_workflows.py`; leitura dos quatro YAML | `[EV]` estático |
| 4 — validador de deploy exige a linha e quatro mutações no self-test, sem remover checagens | `check_deploy_workflows.py --self-test` (21 mutações, incluindo as quatro nomeadas no plano) | `[EV]` |
| 5 — sem `workflow_run`, sem mudança de contextos/protection, sem deploy | `git diff --name-only`; leitura dos triggers | `[EV]` estático |

## Ressalvas obrigatórias

- O verificador falha fechado se o deploy iniciar antes da publicação das provas; sem `workflow_run`/agregador/espera nesta fatia, isso é comportamento esperado do plano aprovado.
- PR de fork usa token somente-leitura: o passo de prova emite `::notice::` e não publica status. SHAs de deploy (`dev`/`main`) não são afetados.
- Statuses/check-runs reais, required GREEN no head do PR, ACR independente, merge em `dev`, canário de deploy e produção: `[NV]`.
- Não foi criada issue, tag, release, PR nem alterada branch protection nesta sessão.

## Rollback

Reverter o commit/PR dos sete arquivos em `dev` e reexecutar `check_gate_proof.py --self-test`, `check_deploy_workflows.py`, `--self-test`, `check_gate_integrity.py` e `check_ci_path_policy.py`. Sem tocar em protection, required, secrets, deploy ou cache.
