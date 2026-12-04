# Test roadmap — PR #519 UI antes/depois

**Escopo:** evidência visual dos ciclos 148/149/150; nenhum comportamento novo.

## Pré-condições
- PostgreSQL 18 isolado (`127.0.0.1:55432`), API `127.0.0.1:3000`.
- `dev-seed.sql`, `scripts/dev-smoke-session.sql`, sessão de Alice selecionada para Acme.
- Conversas Alice↔Bob e Alice↔Carol; uma mensagem da Alice editada.

## Fixture

`dev-seed.sql` não cria DMs. Com a API e a sessão de Alice acima:

```bash
BASE=http://127.0.0.1:3000
AUTH="Authorization: Bearer $TOKEN"
JSON='Content-Type: application/json'

CONV=$(curl -fsS -X POST "$BASE/api/v1/dms" -H "$AUTH" -H "$JSON" \
  -d '{"user_id":"33333333-3333-3333-3333-333333333333"}' | jq -r .id)

MSG=$(curl -fsS -X POST "$BASE/api/v1/dms/$CONV/messages" -H "$AUTH" -H "$JSON" \
  -d '{"content":"Bom dia! Podemos revisar o board hoje?"}' | jq -r .id)

curl -fsS -X POST "$BASE/api/v1/dms/$CONV/messages" -H "$AUTH" -H "$JSON" \
  -d '{"content":"Combinado, obrigado!"}' >/dev/null

curl -fsS -X PATCH "$BASE/api/v1/dms/$CONV/messages/$MSG" -H "$AUTH" -H "$JSON" \
  -d '{"content":"Bom dia! Podemos revisar o board às 15h?"}' >/dev/null

# Resposta do Bob (não há token do Bob nesta fixture):
PGPASSWORD=postgres psql -h 127.0.0.1 -p 55432 -U postgres -d flora -c \
  "INSERT INTO dm_messages (conversation_id, organization_id, sender_id, content, created_at, updated_at)
   VALUES ('$CONV','11111111-1111-1111-1111-111111111111','33333333-3333-3333-3333-333333333333',
           'Claro. Depois das 14h eu te aviso.', NOW()-INTERVAL '1 minute', NOW()-INTERVAL '1 minute');"

CAROL_CONV=$(curl -fsS -X POST "$BASE/api/v1/dms" -H "$AUTH" -H "$JSON" \
  -d '{"user_id":"44444444-4444-4444-4444-444444444444"}' | jq -r .id)
curl -fsS -X POST "$BASE/api/v1/dms/$CAROL_CONV/messages" -H "$AUTH" -H "$JSON" \
  -d '{"content":"Oi Alice, tudo bem?"}' >/dev/null
```
## Passos
1. `/tasks`, sidebar expandida → capturar `01`.
2. Recolher a sidebar → capturar `02`.
3. `/dms`, selecionar Bob → capturar `03`.
4. Editar a primeira mensagem da Alice → capturar `04`; cancelar.
5. Excluir a primeira mensagem **da Alice** → capturar `05`; cancelar.
6. Digitar "rascunho para o Bob" e trocar para Carol → capturar `06`.
7. Repetir 1–3 e 6 no build antes; 1–6 no depois; mesmo viewport. (Editar/Excluir não existem no antes.)

## Critério
- Antes não mostra o item de DMs, ações, selo nem limpeza de rascunho.
- Depois mostra todos; a captura não pode ser alterada por script de página.
- Sem dados reais/sensíveis; os nomes e e-mails vêm do seed.
