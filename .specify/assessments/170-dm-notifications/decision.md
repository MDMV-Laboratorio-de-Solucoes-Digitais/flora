# Decision - 170

Veredito: go

- **Classificação**: `IMPLEMENTAÇÃO` (fecha a lacuna de notificação in-app em DMs, com consumidor real).
- **Score**: impacto 4 × confiança 4 × fechamento 2 × esforço⁻¹ (1/3) × risco⁻¹ (1/2) = **5.33/3125**. Critério: melhora o pilar de comunicação/notificações; `fechamento` 2 porque não encerra um item inteiro do backlog, mas cobre uma lacuna verificada do fluxo de DM.
- **DoD**: uma DM recebida gera uma única notificação não lida `DirectMessage` para o par, com link `/dms`; provado por contrato DB + gates + label no frontend.
- **Rollback**: reverter merge.
