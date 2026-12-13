# Idea Intake: remover métodos pool-direct mortos de SessionRepository

- **Slug**: 220-pool-direct-sessions
- **Created**: 2026-12-13
- **Source**: pasted text (operador: "orchestrate and ultrathink" v5.1) + apontamento de ACRs anteriores registrado no resumo de sessão
- **Type**: fix
- **Desvios**: rota curta (§6 do prompt assess) — 1 eixo sequencial sem spawn (autor único: orquestrador), eixo único `censo-de-chamadores`; define/shape compactos; decide integral.

## Idea (as captured)

> orchestrate and ultrathink [ciclo 80/20 v5.1 — sem feature nomeada no disparo]

## Restated

Os ciclos anteriores deixaram registrado um resíduo: métodos de `SessionRepository` que acessam `sessions` direto pelo pool (sem GUC/secdef) — sob o flip futuro para `flora_app` com FORCE RLS eles falhariam silenciosamente ou com erro espúrio. A pergunta deste ciclo: esse resíduo tem consumidor vivo que precise de endurecimento, ou é superfície morta a remover?

## Origin & Context

- **Raised by**: orquestrador, a partir das notas de ACR/resumo das specs 214/217 ("remaining pool-direct reads (`revoke_all_for_user`, `update_last_activity` noted by ACRs)")
- **Trigger**: flip RLS operacional pendente (ato do SWE) torna o resíduo um defeito latente datado — qualquer wiring futuro desses métodos pós-flip nasceria quebrado

## First-Glance Unknowns

- [NEEDS CLARIFICATION: NC-1 — algum chamador vivo (api/core/ws/testes) usa os métodos pool-direct de sessão?]
- [NEEDS CLARIFICATION: NC-2 — remover fere algum piso de contrato DB (contagem de testes) ou só o conteúdo de asserções?]
