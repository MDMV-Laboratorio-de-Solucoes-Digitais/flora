# Converge 223 — WS resync on lag (append-only)

- Desenho fiel à Option 2: variante aditiva no servidor, reuso do catch-up existente no cliente via helper `runCatchup()` compartilhado com o handler de `open`.
- Ajuste pós-lint: `runCatchup` posicionado no bloco de métodos privados (regra `unicorn/consistent-class-member-order` do gate de lint do frontend).
- Semântica: um aviso por episódio de Lagged; resync idempotente (upserts/snapshots existentes). Nenhuma retenção nova de envelopes.
- Pendente: CI remoto no head exato + ACR (tríade).
