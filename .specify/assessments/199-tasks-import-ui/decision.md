# Decision — 199 UI de importação de tarefas em JSON

**Veredito: go** (frontend conforme shape.md; backend da spec 198 já em produção).

- Fecha o follow-up nomeado da spec 198 espelhando o fluxo CSV provado, com e2e real de importação (arquivo em memória → resumo → board).
- Critério 80/20 (Anexo F): candidato `IMPORTUI-217a` IMPLEMENTAÇÃO, 3 × 4 × 2 × 3 × 4 = **288/3125**.
- Risco contido: mudança aditiva na página (um botão, um input, um handler); nenhum contrato existente muda.
