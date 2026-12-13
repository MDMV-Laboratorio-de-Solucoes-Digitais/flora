# Analyze 223 — spec → plan → tasks consistency (read-only gate)

## Coverage
| FR | Plan step | Task | Covered |
|---|---|---|---|
| FR-001 | 1 | T001 | yes |
| FR-002 | 1 | T001 | yes |
| FR-003 | 2 | T002 | yes |
| FR-004 | 1, 2 | T001, T002 | yes |
| FR-005 | 3 | T003 | yes |

## Order check
Servidor (T001) → cliente (T002) → provas (T003) → PR (T004). Independentes entre si; testes provam cada lado isoladamente (contrato de fio = teste de serialização).

## Ambiguities resolved here
- `skipped` é `u64` no tokio (`Lagged(u64)`) — payload direto, sem conversão.
- O helper `runCatchup()` roda após os subscribes no `open` (antes, o sync do canal disparava logo após o subscribe do canal e antes dos subscribes DM): reordenação de iniciação síncrona, benigna — fetch REST e frames WS são canais independentes e os upserts são idempotentes (apontado pela ACR r1; texto corrigido aqui).
- Cliente antigo recebendo `ResyncRequired`: switch atual não tem default explícito visível? — o teste existente "ignores unknown/invalid" cobre o parser; o case novo é aditivo e o fallback permanece não-lançar (A1 do assess).

## Risks
- Tempestade de resync: um aviso por episódio de Lagged (o recv seguinte sai do estado); sync é idempotente (upsert por id).
- Frontend: `bun.lock`/`package-lock.json` intocados (sem deps novas).

## Verdict
Consistent. Proceed to taskstoissues (R6: `223-T001`… keys) and implementation.
