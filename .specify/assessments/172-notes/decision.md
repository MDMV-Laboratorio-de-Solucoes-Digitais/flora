# Decision - 172

Veredito: go

- **Classificação**: `IMPLEMENTAÇÃO` (item P1 com consumidor real, primeira fatia da Fase 7).
- **Score**: impacto 4 × confiança 3 × fechamento 3 × esforço⁻¹ (1/4) × risco⁻¹ (1/3) = **3.0/3125**. Critério: fecha parte do item P1 "notas/docs markdown"; risco médio por ser módulo novo.
- **DoD**: um membro cria, lista, lê, edita e exclui uma nota do seu workspace; outra org não a vê; a UI mostra editor + preview escapado. Prova: contratos DB + gates + unit do renderer.
- **Rollback**: reverter merge.
