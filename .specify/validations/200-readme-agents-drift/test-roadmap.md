# Test roadmap — 200 README/AGENTS drift closing

- Escopo/IDs: `DOC-200a` (GOVERNANÇA — falso-verde documental demonstrável); fecha o gap nº 4 da auditoria de completude de 2026-12-02 em `OBJETIVO.md` ("reconciliar README") na parte viva do README. Fluxo trivial direto (§4 do prompt de orquestração): sem assess/spec nova.
- Pré-condições: worktree própria `.specify/queue/worktrees/200-readme-drift` a partir de `github/dev@492bed37e`; branch `feat/200-readme-agents-drift`.
- Superfície: CLI/HTTP (sem UI de produto) — capturas de terminal bastam; `N/A — sem superfície de usuário`.
- Rollback: revert do(s) commit(s) do merge; nenhum dado/runtime afetado.

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `python3 scripts/ci/check_gate_integrity.py` na worktree | PASS com contagens vivas (sem números copiados) | sim |
| 2 | `python3 scripts/ci/check_ci_path_policy.py` + `check_ci_canaries.py --self-test` | PASS (sanidade dos guards citados no README) | sim |
| 3 | Script de existência dos paths referenciados no novo `AGENTS.md` | 0 ausentes | sim |
| 4 | `FLORA_WEB_URL=https://flora.mdmv.qzz.io FLORA_API_URL=https://flora-api.mdmv.qzz.io python3 scripts/deploy/check_endpoints.py --timeout 8` | `ok=true`, 7 probes 200 (produção vigente, pré-merge de #772) | sim (read-only) |
| 5 | `git diff --check` + inspeção do diff (só `AGENTS.md`/`README.md`/artefatos do ciclo) | limpo; nenhum path alheio | sim |
| 6 | Tríade no PR: CI verde ao vivo no head exato + ACR independente | required SUCCESS; ACR sem blocker determinístico | parcial (ACR = agente revisor) |

Fora de escopo (Tier 4/SWE, no pacote de escalonamento do PR de promoção): merge/tag `v0.39.0`, passo 2 do ADR-0006, remoção de envs `FLORA_BOOTSTRAP__*` em produção, validação com IdP real, carga 2 vCPU/4 GB.
