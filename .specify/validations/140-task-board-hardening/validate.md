# Validação R4 — ciclo 140: Endurecimento do quadro de tarefas

- **Status**: PASS local; `[NV]` CI remoto no head do PR, ACR pós-push e promoção `dev -> main`.
- **Comportamento final**: `assignee_name` escopado à organização da sessão (nome `null` para atribuição cross-org legada, `assignee_id` preservado); `<select>` de status/responsável reverte ao valor persistido em falha de `PATCH`; rótulos nunca exibem UUID; foco e regiões vivas corrigidos no fluxo de exclusão/erro.
- **Evidência**: `.specify/validations/140-task-board-hardening/evidence.md` (tabela comando → saída), `captures/` (3 PNG) e `test-roadmap.md`.
- **Gates**: `cargo fmt`/`clippy`/`deny`/`test --workspace` (148 passed / 95 ignored) RC 0; contrato `contract::tasks::db::db_` `9 passed`; `check_gate_integrity.py` PASS (11 legs / 95); `check_deploy_workflows.py` + `--self-test` PASS; frontend `check` 0/0, `lint` limpo, Vitest `server` 24 arquivos / 106 testes, `build` ok; E2E `4 passed` com 20 pontos WCAG 2.2 AA sem achados.

## Agentic Code Review

- **Rodada 1** (`ACR140TaskBoard`, contexto/provider independente) — `Verdict: correct`; sem blockers. Achados: `aria-busy` inerte (`medium`), foco perdido quando o quadro desmonta (`medium`), `catch` amplo revertendo mutação aceita após falha de recarga (`low`). Todos corrigidos antes da rodada 2.
- **Rodada 2** (`ACR140Round2`) — `Verdict: correct`; sem blockers. Confirmou as três correções (`isMutating` com reset em `finally`, fallback `#task-list-title`, `catch` estreitado) e não introduziu regressão.
- **Advisories remanescentes (não bloqueantes, dono = próximo ciclo)**:
  1. `isMutating` é booleano e é limpo antes da recarga; mutações sobrepostas podem apagar `aria-busy` cedo (sugestão: contador de profundidade).
  2. Duas mudanças rápidas no mesmo `<select>` podem resolver fora de ordem; o select não é desabilitado durante a requisição.
  3. `KanbanBoard` depende do id de página `#task-list-title` (contrato DOM implícito; prop/callback seria mais robusto).
  4. `find_member_names_in_tx` não filtra `users.is_active` (mesmo comportamento anterior; sem regressão).

## Rollback

Reverter o merge do PR; sem migrations, sem dados alterados, sem dependências novas.
