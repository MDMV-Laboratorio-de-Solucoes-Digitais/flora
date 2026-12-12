# Validate — 222 assignee_id no import de tarefas (spec 204) (R4)

**Veredito: aprovado** (paridade com o create provada nos dois formatos).

- [x] FR-001/003: assignee válido persistido no banco nos dois formatos (asserts de `assignee_id` por título); UUID inválido no CSV pula a linha com `invalid assignee_id: …` (prova do `restore_formula` preservada como item próprio `'=SUM(A1)` sem assignee, imported 3 / skipped 3 no CSV).
- [x] FR-002: assignee cross-org no JSON aborta com 422 e zero linhas criadas (assert de ausência no banco); guardas são os mesmos do create (org + TASK_ASSIGN), deduplicados por conjunto.
- [x] FR-004: nenhum payload existente muda (campo opcional); contratos pré-existentes verdes com asserts originais preservados exceto contadores afetados pela nova linha inválida do CSV.
- [ ] CI remoto GREEN no head exato + ACR independente — pendentes até o PR.
- [NV] Notificação de atribuição em massa sob load (best-effort por linha, mesmo desenho do create em lote unitário); UI para informar o campo (payloads atuais seguem sem ele).
