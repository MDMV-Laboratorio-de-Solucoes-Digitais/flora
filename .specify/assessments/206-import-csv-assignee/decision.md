# Decision — 206 responsável no import CSV

**Veredito: go** (backend mínimo + 1 linha de UI, conforme shape.md).

- Fecha a assimetria JSON×CSV deixada pela spec 205 reusando o caminho de guardas da spec 204 — nenhuma regra nova de autorização.
- Critério 80/20 (Anexo F): candidato `CSV-224a` IMPLEMENTAÇÃO, 3 × 5 × 2 × 4 × 4 = **480/3125**. Persistência de auditoria (144) fica para ciclo futuro: exige migração/RLS/endpoint e churn de piso.
- Risco contido: campo multipart opcional; sem ele o comportamento é byte-idêntico; screenshots obrigatórios (regra 218/219).
