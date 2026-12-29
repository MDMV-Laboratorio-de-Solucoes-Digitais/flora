# Test roadmap — docs-state-audit-20261221

**Escopo:** finalizar três arquivos documentais herdados sujos: correção factual em
`AGENTS.md` (contagem das funções SECURITY DEFINER e pasta curada de screenshots) e
apêndice histórico de 2026-12-21 em `OBJETIVO.md`/`ROADMAP.md` (append-only). Sem
mudança de código, runtime, migração, workflow ou proteção.

**Pré-condições:** worktree `.specify/queue/worktrees/docs-state-audit`, branch
`docs/state-audit-20261221`, base `origin/dev@71604332d`.

| # | Ação | Resultado esperado | Automatizável? | Superfície |
|---|---|---|---|---|
| 1 | `git diff --check` | RC 0, sem whitespace quebrado | Sim | CLI |
| 2 | `grep -n 'ready == 16\|SECURITY DEFINER' flora-api/src/main.rs` | contagem `ready == 16` confere com o texto do AGENTS.md | Sim | CLI |
| 3 | `grep -n 'screenshots/' AGENTS.md` | pasta curada citada conforme regra vigente | Sim | CLI |
| 4 | `grep -c '^## Estado verificado — 2026-12-21' OBJETIVO.md ROADMAP.md` | 1 bloco em cada arquivo; sem remoções no diff | Sim | CLI |
| 5 | `python3 scripts/ci/check_ci_path_policy.py` e `check_gate_integrity.py` | PASS | Sim | CLI |
| 6 | CI remoto no head do PR | `ci-gate` e `rust-gate` verdes | Sim | GitHub Actions |

**Capturas:** `N/A — sem superfície de usuário`; mudança exclusivamente documental.
O kit `docs/media/docs-state-audit-20261221/` traz páginas didáticas com identidade MDMV.

**Rollback:** reverter os commits da branch; nenhum efeito em runtime, CI ou produção.
