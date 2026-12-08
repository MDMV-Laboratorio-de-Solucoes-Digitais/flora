# Decision - 173

Veredito: go

- **Classificação**: `CORREÇÃO` (round-trip export→import corrompe títulos, com teste de regressão).
- **Score**: impacto 3 × confiança 5 × fechamento 2 × esforço⁻¹ (1/1) × risco⁻¹ (1/1) = **30/3125** (denominador 3125). Critério: bug de dados com consumidor real (backup/migração), baixo esforço.
- **DoD**: `restore_formula(neutralize_formula(v)) == v` para `v` iniciado por `= + - @`, `'texto` preservado, e o contrato de import cria a tarefa `=SUM(A1)` a partir de `'=SUM(A1)`. Prova: testes unitários + contrato + gates.
- **Rollback**: reverter merge.
