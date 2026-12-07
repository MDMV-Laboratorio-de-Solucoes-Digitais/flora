# Intake - 168

- **Origem**: follow-up registrado no ledger do ciclo 167 (`2026-12-06T23:30:09Z`): "deterministic presence e2e follow-up".
- **Problema observado [EV]**: `apps/frontend/tests/e2e/seed-flow.e2e.ts:600` falhou com timeout de 15s esperando `Offline` após `bobContext.close()`. O mesmo head teve um run FAILURE e um run SUCCESS em duplicidade (`47620702153` vs `47620742207`, PR #599, registrado em `2026-12-06T21:06:22Z`).
- **Contexto**: o ciclo 167 corrigiu o produto (resync de presença no catchup do WS). O e2e continua com uma corrida própria do teste: após `page.reload()`, a asserção `Online` vem do snapshot REST, não prova que o socket novo de Alice está aberto; o evento `PresenceChanged` de Bob pode ser publicado antes disso e não tem replay.
- **Escopo**: sincronizar o teste com a abertura do WS antes de derrubar o socket de Bob. Sem mudança de comportamento do produto.
- **Fora de escopo**: tracker de presença do servidor, polling, retries do e2e (o `jti` é one-shot), aumento de timeout.
- **Evidência**: `flora-api/src/routes/websocket.rs:900` (leave → publish), `forward_hub_event` (Org → PresenceChanged), `apps/frontend/src/routes/(app)/dms/+page.svelte:465-469` (catchup → resync).
