# Plan 223 — ResyncRequired no lag do hub WS

Base `github/dev` fresca no ato da branch. Assessment: `.specify/assessments/223-ws-resync-on-lag/` (`Verdict: go`, Option 2).

1. **Servidor** (`flora-api/src/routes/websocket.rs`): variante `ResyncRequired` no enum (após `PresenceChanged`/antes de `MessageSent`, com doc comment); no branch `Lagged`, enviar via `send_ws_response` e `break` em caso de erro; unit test de serialização no módulo `tests` existente.
2. **Cliente** (`apps/frontend/src/lib/api/websocket.ts`): union + helper `runCatchup()` extraído do handler de `open` (canal ativo + DM listeners×assinaturas) chamado pelo `open` e pelo novo case; unit test em `websocket.test.ts` espelhando o teste de catchup-on-open existente.
3. **Provas**: fmt/clippy/test workspace (Rust), frontend check + unit server, leg websocket DB 13 em PG18 descartável, oráculo; PR com tríade.

Rollback: reverter os commits — clientes novos logam/ignoram tipo desconhecido no caminho antigo (warn-only volta a ser o comportamento).
