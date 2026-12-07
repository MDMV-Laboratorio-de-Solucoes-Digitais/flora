# Decision - 171

Veredito: go

- **Classificação**: `IMPLEMENTAÇÃO` (fecha o item P1 "import/export" com consumidor real).
- **Score**: impacto 4 × confiança 3 × fechamento 3 × esforço⁻¹ (1/4) × risco⁻¹ (1/3) = **3.0/3125** (denominador 3125). Critério: item explícito do backlog P1; esforço e risco médios por tocar API, parser e UI.
- **DoD**: o usuário exporta as tarefas de um workspace em CSV e reimporta um CSV criando tarefas válidas, com linhas inválidas reportadas; provado por 2 contratos DB + gates.
- **Rollback**: reverter merge.
