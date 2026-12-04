# Test roadmap — PR #519 UI antes/depois

**Escopo:** evidência visual dos ciclos 148/149/150; nenhum comportamento novo.

## Pré-condições
- PostgreSQL 18 isolado (`127.0.0.1:55432`), API `127.0.0.1:3000`.
- `dev-seed.sql`, `scripts/dev-smoke-session.sql`, sessão de Alice selecionada para Acme.
- Conversas Alice↔Bob e Alice↔Carol; uma mensagem da Alice editada.

## Fixture

`dev-seed.sql` não cria DMs. Com a API e a sessão de Alice acima:

```bash
# Bob = 33333333-3333-3333-3333-333333333333; Carol = 44444444-4444-4444-4444-444444444444
curl -X POST :3000/api/v1/dms -H "Authorization: Bearer $TOKEN" -d '{"user_id":"33333333-3333-3333-3333-333333333333"}'
curl -X POST :3000/api/v1/dms/$CONV/messages -H "Authorization: Bearer $TOKEN" -d '{"content":"Bom dia! Podemos revisar o board hoje?"}'
curl -X PATCH :3000/api/v1/dms/$CONV/messages/$MSG -H "Authorization: Bearer $TOKEN" -d '{"content":"Bom dia! Podemos revisar o board às 15h?"}'
# resposta do Bob (fixture SQL): INSERT INTO dm_messages (... sender_id Bob, created_at NOW()-INTERVAL '1 minute')
# Carol: mesmo POST /dms com o UUID da Carol + uma mensagem
```

- Builds: `github/main@dc72b38` em `:4181` e `github/dev@eb098a9` em `:4180`.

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
