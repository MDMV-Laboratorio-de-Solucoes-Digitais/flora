# Decision - 174

Veredito: go

- **Classificação**: `IMPLEMENTAÇÃO` (integra o módulo de notas ao consumidor de busca).
- **Score**: impacto 3 × confiança 4 × fechamento 2 × esforço⁻¹ (1/2) × risco⁻¹ (1/2) = **6.0/3125** (denominador 3125). Critério: completa o valor das notas recém-entregues; risco baixo/médio.
- **DoD**: uma nota do workspace aparece em `/api/v1/search?q=` como `result_type: "note"` para a org dona, some após delete e não vaza para outra org. Prova: contrato DB + gate + gates frontend.
- **Rollback**: reverter merge.
