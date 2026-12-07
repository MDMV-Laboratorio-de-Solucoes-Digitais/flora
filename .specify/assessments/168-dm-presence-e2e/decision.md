# Decision - 168

Veredito: go

- **Classificação**: `CORREÇÃO` (flake de teste com consumidor real: CI advisory `e2e-browser` e desenvolvedores).
- **Score**: impacto 3 × confiança 4 × fechamento 3 × esforço⁻¹ (1/2) × risco⁻¹ (1/2) = **9/3125**. Critério: fecha o follow-up determinístico de presença registrado no 167; candidatos de release/RLS/bootstrap exigem autorização Tier 4 e ficam inelegíveis.
- **DoD**: `seed-flow.e2e.ts` aguarda o catchup do WS antes de fechar Bob; comportamento observável: a asserção `Offline` ao vivo não pode mais perder o evento por socket ainda não aberto. Prova: gates frontend + `seed-flow.e2e.ts` PASS em PG18 descartável + `e2e-browser` remoto verde nos dois eventos do PR.
- **Rollback**: reverter o merge (um arquivo de teste).
