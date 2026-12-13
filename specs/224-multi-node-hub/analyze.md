# Analyze 224 — spec → plan → tasks consistency (read-only gate)

## Coverage
| FR | Plan step | Task | Covered |
|---|---|---|---|
| FR-001 | 1 | T001 | yes |
| FR-002 | 2 | T002 | yes |
| FR-003 | 3 | T003 | yes |
| FR-004 | 3 | T003 | yes |
| FR-005 | 1, 2, 4 | T001, T002, T004 | yes |

## Order check
Envelope (T001) → messaging (T002) → wiring (T003) → provas (T004) → PR (T005). T003 depende das APIs de T001/T002; o teste ignorado de T002 é independente e prova o subscribe antes do wiring completo.

## Ambiguities resolved here
- Anti-eco simétrico: out só encaminha `origin==self`; in só aceita `origin!=self` — evento de A chega a B uma vez e B não o re-publica (predicado out falso para ele em B). Sem isso, A→B→Valkey→C duplicaria.
- O receiver extra do relay-out pode lagar sob rajada >256: warn+continue (a entrega local segue; cross-node perde-ake — best-effort documentado, ResyncRequired cobre sockets).
- `PresenceChanged` relayado como os demais: usuários veem presença cross-node; contadores seguem locais (um usuário só no nó A aparece online em B via relay do evento de transição — correto; o inverso (snapshot inicial) continua local — aceito e documentado).
- Handles das tarefas no AppState: drop não aborta JoinHandle (detached) — vida útil do processo; testes que constroem AppState sem messaging não sobem relay nenhum.

## Risks
- Subscribe do redis crate com Valkey real: provado pelo teste ignorado local (A1) antes do merge; falha = erro alto no ensaio, nunca silenciosa em produção (warn + retry 5s).
- Serialização de envelope com payloads grandes: eventos são pequenos; publish já mede latência no padrão existente.

## Verdict
Consistent. Proceed to taskstoissues (R6: `224-T001`… keys) and implementation.
