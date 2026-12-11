# Test roadmap — 206 promote client suite to required gate

- Escopo/IDs: `GATE-206a` (GOVERNANÇA — falso-verde demonstrável): o job required `frontend-build` executava só o projeto Vitest `server`; o projeto `client` (browser Chromium) apodreceu advisory (9 falhas encontradas no ciclo 205) sem nenhum gate required observá-lo.
- Pré-condições: worktree própria de `github/dev@c2484b8ec`; suíte client verde localmente desde o ciclo 205.
- Superfícies: N/A — sem superfície de usuário (mudança de workflow CI).
- Rollback: revert do merge (remove os dois steps; nenhum contexto/proteção muda).

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `bun run test:unit -- --run --project client` na worktree | 15/15 passed (pré-condição de promoção) | sim |
| 2 | `check_ci_path_policy.py`, `check_ci_canaries.py` (+`--self-test`), `check_gate_integrity.py`, `check_deploy_workflows.py` | todos PASS com os steps novos | sim |
| 3 | Inspeção do diff: só `.github/workflows/ci.yml` (+7 linhas); nome do job/contexto inalterados; gate-proof continua último step | escopo mínimo | sim |
| 4 | CI remoto no PR: `frontend-build` verde **com** os steps novos (install chromium + client) | SUCCESS no head exato | sim |
| 5 | ACR independente | sem blocker determinístico | parcial (agente revisor) |

Fora de escopo: trocar nomes de checks/proteções (Tier 4), cache de browser (follow-up se o download pesar), timeout do job (20 min atuais comportam install+client com folga observada local).
