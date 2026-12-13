# Validation — 224 multi-node hub

**Approved** (2026-12-13, ciclo autônomo sob assessment 224 `Verdict: go`).

| FR | Verdict | Evidence |
|---|---|---|
| FR-001 envelope serializável + origin/predicados | PASS | unit round-trip ×2 + predicados verdes |
| FR-002 publish/subscribe `flora:hub:v1` | PASS | teste ignorado contra Valkey real verde |
| FR-003 relays no AppState com guarda anti-eco | PASS por inspeção + predicados; runtime multi-nó `[NV]` | código + leg websocket 13/13 (mono-nó inalterado) |
| FR-004 presença relayada best-effort documentada | PASS | relay uniforme; contadores per-node no código |
| FR-005 degradação sem messaging | PASS | spawn condicionado a `messaging_service.is_some()`; suíte workspace verde |

`[NV]` Remote CI no head exato do PR e ACR (tríade); entrega real entre duas réplicas em produção (deployment segue mono-nó até o operador escalar).
