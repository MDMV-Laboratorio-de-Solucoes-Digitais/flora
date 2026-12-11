# Test roadmap — 208 INBOX triage + MWG color-scheme sync

- Escopo/IDs: `TRIAGE-208a` (processar INBOX sob autorização do operador, delegando necessidades externas): flora INBOX ×3 (MWG, repaginação CI, correções interagentes) + 13 `INBOX-flora-*` na Autonoma; entrega = disposições anexadas aos INBOX locais + delegação consolidada na Autonoma + fix do finding do legacy-scan.
- Pré-condições: worktree própria de `github/dev@b71a1006f`.
- Superfícies: N/A — sem superfície nova (o fix toca o script inline de tema já existente; prova via scan + suítes).
- Rollback: revert do merge (disposições documentais revertem junto; o fix de tema é aditivo).

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `check_endpoints.py` produção + staging (somente leitura) | `ok=true` 7/7 nos dois | sim |
| 2 | `legacy-scan` pinado (`modern-web-guidance@1.0.3`, telemetria off) | baseline registrada; pós-fix **0 findings** | sim |
| 3 | `bun run check` / `lint` / `test:unit` (server+client) / `build` | todos verdes | sim |
| 4 | Tríade no PR: CI head exato + ACR | required SUCCESS; sem blocker | parcial (ACR) |

Fora de escopo: executar itens Tier 4 delegados (agregador, RLS runtime, envs Coolify, ponte terceiro repo, separação SWE, roteamento de harnesses); `must_change_password` (assess próprio em ciclo futuro); editar o repo da Autonoma além do arquivo de delegação em `.specify/memory/`.
