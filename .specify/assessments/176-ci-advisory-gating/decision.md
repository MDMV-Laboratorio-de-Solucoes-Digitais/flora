# Decision - 176

Veredito: go

- **Classificação**: `GOVERNANÇA`/infraestrutura (otimização de CI documentada, dentro da instrução obrigatória). Não enfraquece gate: só condiciona jobs advisory.
- **Score**: impacto 3 × confiança 4 × fechamento 2 × esforço⁻¹ (1/2) × risco⁻¹ (1/1) = **12/3125** (denominador 3125).
- **DoD**: `changes` decide `ui`/`deps`; e2e só roda com `ui`, com cache e lockfile congelado; vet só com `deps`; os 4 required intactos e o PR do ciclo verde.
- **Rollback**: reverter merge.
