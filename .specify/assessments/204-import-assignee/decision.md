# Decision — 204 assignee_id no import de tarefas

**Veredito: go** (backend conforme shape.md; nenhum arquivo frontend muda).

- Fecha a paridade do import com o create unitário no campo responsável, reusando os guardas provados em vez de inventar regras novas.
- Critério 80/20 (Anexo F): candidato `ASSIGNEE-222a` IMPLEMENTAÇÃO, 3 × 4 × 2 × 3 × 3 = **216/3125**.
- Risco contido: campo opcional (payloads atuais seguem válidos), guardas idênticos aos do create, piso de contratos inalterado (asserts estendidos).
