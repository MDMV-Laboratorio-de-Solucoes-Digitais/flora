# Analyze 208 — DM before pagination (gate pré-implementação, read-only)

Cobertura FR→T:
- FR-001 → T001 (repo DESC+LIMIT/`id <`) + T002 (branch) + T003 (contrato 5 msgs/limit=2) ✓
- FR-002/FR-003 → T002 (parse 422/`field=before`, exclusividade) + T003 (casos inválido/combinado) ✓
- FR-004 → T002 (default/`after` intactos) + regressão dos contratos `dms` existentes ✓
- FR-005 → T001/T002 (mesma `TenantTx`/guard) + T003 (não-participante 403) ✓
- FR-006 → T004+T005+T006 + T008 (capturas) ✓

Consistência: ids UUIDv7 tornam `id < cursor` equivalente à ordem do timeline já usada por `after` (`id >`) — sem cursor composto novo. Nenhuma migração → nenhum churn de schema/RLS; único piso tocado é `dms` 24→25 nos dois arquivos do lockstep. Nenhum conflito com a worktree ativa 225 (paths disjuntos; spec 207 é dela, esta é 208). Sem esclarecimentos bloqueantes (R3 não exercido).

Veredito: consistente — liberar para implement (T001→T008).
