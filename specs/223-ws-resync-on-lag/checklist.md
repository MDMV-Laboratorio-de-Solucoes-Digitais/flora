# Checklist — 223 WS resync on lag

- [ ] Variante `ResyncRequired{skipped}` no enum Rust + envio no Lagged (break em erro de envio)
- [ ] Cliente: union + case + helper `runCatchup()` compartilhado com o handler de open
- [ ] Unit tests dos dois lados (serialização Rust; dispatch/catchup TS)
- [ ] Leg websocket DB 13/13 em PG18 descartável
- [ ] fmt/clippy/test workspace + frontend check/unit verdes; oráculo 170
