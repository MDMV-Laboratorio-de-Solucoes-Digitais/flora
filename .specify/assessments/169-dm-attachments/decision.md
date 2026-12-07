# Decision - 169

Veredito: go

- **Classificação**: `IMPLEMENTAÇÃO` (fecha o último gap implementável explícito do Seed em DMs).
- **Score**: impacto 5 × confiança 3 × fechamento 4 × esforço⁻¹ (1/4) × risco⁻¹ (1/4) = **3.75/3125**. Critério: consumidor real (usuários de DM); risk alto por tocar migração, API e UI.
- **DoD**: uma DM pode carregar um anexo enviado pelo autor, listado nos metadados, baixado pelo par com auth de DM, e removido ao apagar a mensagem. Prova: contratos DB novos em PG18 + gates Rust/frontend + fluxo `/dms` do e2e.
- **Rollback**: reverter o merge; a migração aditiva permanece aplicada sem uso.
