# Test roadmap — 207 Playwright browser cache

- Escopo/IDs: `CACHE-207a` (GOVERNANÇA-otimização, advisory registrado da ACR do ciclo 206): cache de `~/.cache/ms-playwright` nos dois jobs que instalam Chromium (`frontend-build` em ci.yml, `e2e-browser` em rust.yml), chave idêntica por lockfiles.
- Pré-condições: worktree própria de `github/dev@00655398d`.
- Superfícies: N/A — sem superfície de usuário (mudança de workflow CI).
- Rollback: revert do merge (remove os dois steps de cache; installs voltam a baixar sempre).

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `check_ci_path_policy.py` + `check_ci_canaries.py` (+`--self-test`) + `check_gate_integrity.py` + `check_deploy_workflows.py` | todos PASS com os steps novos | sim |
| 2 | Parse YAML dos dois workflows | válido | sim |
| 3 | CI remoto no PR: `frontend-build`/`e2e-browser` verdes com cache miss→save; run seguinte (push p/ dev) com hit | install só baixa o que falta; tempos menores | sim |
| 4 | ACR independente | sem blocker | parcial (agente revisor) |

Fora de escopo: cache de outros artefatos (bun/rust já cacheados), mudança de timeouts/required, pin de versão do Playwright além dos lockfiles já versionados.
