# Define - 168

## Requisitos funcionais

- **FR-001**: antes de `bobContext.close()`, o teste MUST aguardar uma resposta de catchup do WS (`GET /api/v1/dms/{id}/messages` com cursor `after`), garantindo que o socket de Alice está aberto e inscrito no hub.
- **FR-002**: a asserção `Offline` MUST continuar sendo ao vivo (sem reload) e com o mesmo timeout de 15s; a correção não pode mascarar a corrida com espera artificial.
- **FR-003**: nenhum comportamento do produto, timeout de produção, retry do Playwright ou gate pode ser alterado.

## Não-objetivos

- Alterar `PresenceTracker`, o hub ou o resync do produto (já fechados no 167).
- Polling periódico de presença.
- Adicionar retries ao e2e.

## Critérios de sucesso

- **SC-001**: `bun run check`, `bun run lint` e `bun run test:unit -- --run --project server` verdes.
- **SC-002**: `seed-flow.e2e.ts` PASS em stack PostgreSQL 18 descartável local (inclui o passo de presença).
- **SC-003**: `e2e-browser` remoto SUCCESS nos dois eventos do PR.
