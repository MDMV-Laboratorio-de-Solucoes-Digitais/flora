# Analyze — 190 workspace export (gate pré-implementação)

**PASS — sem conflitos.** Consistência spec→plan→tasks verificada contra o código em 2026-12-11:

- Todas as fontes de dados do plano existem com as assinaturas assumidas: `list_all_for_export_in_tx` (tasks), `find_by_channel_id_after_in_tx` (keyset), `list_by_workspace_in_tx` (notes, Vec), `find_by_workspace_id_in_tx` (files, paginado via trait), `find_by_organization_id_in_tx` (membership), `find_by_workspace_id_in_tx` (channels), guards `ensure_workspace_in_org_in_tx`/`finish_tenant_tx` (padrão do módulo workspace).
- FR-002 (membership) espelha o precedente `export_tasks` (tasks.rs) — mesmo helper de membro, mesmo 403/422.
- Nenhuma migration/dependência nova; piso `workspace` é o único leg tocado (lockstep em 3 lugares nomeados na T005).
- R1 satisfeito: `decision.md` com `Veredito: go` antes deste ponto.
