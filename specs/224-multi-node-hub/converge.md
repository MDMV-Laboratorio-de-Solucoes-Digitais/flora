# Converge 224 — hub multi-nó via relay Valkey (append-only)

- Desenho fiel à Option 2: tópico único `flora:hub:v1`, relay-out só `origin==self`, relay-in só `origin!=self` (anti-eco simétrico), reconexão simples de 5s no subscribe.
- Ajuste de implementação registrado: as tarefas do relay são **destacadas** (handles descartados intencionalmente) em vez de guardadas no AppState — guardar quebraria `Clone` do state e todos os literais de teste; vida útil do processo é o contrato certo para relays de infraestrutura. Spec/plan ajustados.
- Presença relayada como os demais eventos (best-effort); contadores seguem per-node — documentado no código e no assess (NC-2).
- Pendente: CI remoto no head exato + ACR (tríade).
