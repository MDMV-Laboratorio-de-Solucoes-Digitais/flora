# Analyze — 204 assignee_id no import de tarefas (gate pré-implementação)

**PASS — sem conflitos.** Consistência spec→plan→tasks verificada contra o código em 2026-12-12:

- Os guardas reutilizados são exatamente os de `create_task` (`ensure_user_in_org_in_tx`, `ensure_any_permission_in_tx` com `TASK_ASSIGN_PERMISSIONS`) e o helper de notificação é o mesmo dos creates — nenhuma regra nova de autorização.
- `validate_import_row` já é o único ponto de validação dos dois formatos; adicionar o campo ali mantém CSV/JSON em paridade por construção.
- Estender testes existentes (sem novo fn) mantém o piso do leg e o oráculo sem churn de lockstep.
- R1 satisfeito: `decision.md` com `Veredito: go`.
