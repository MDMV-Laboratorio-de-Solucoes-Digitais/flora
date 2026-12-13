# Checklist — 223 WS resync on lag

- [x] Variante `ResyncRequired{skipped}` no enum Rust + envio no Lagged (break em erro de envio)
- [x] Cliente: union + case + helper `runCatchup()` compartilhado com o handler de open
- [x] Unit tests dos dois lados (serialização Rust; dispatch/catchup TS)
- [x] Leg websocket DB 13/13 em PG18 descartável
- [x] fmt/clippy/test workspace + frontend check/unit verdes; oráculo 170
