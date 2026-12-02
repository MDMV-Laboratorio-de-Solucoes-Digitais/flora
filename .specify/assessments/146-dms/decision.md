# Decision - 146: DMs 1:1 por organização

- **Decided**: 2026-12-02 · **Veredito: go** · **Classificação**: `IMPLEMENTACAO`

## Scorecard

| Critério | Rating | Justificativa |
|---|---|---|
| Problem validity | strong | item P0 do OBJETIVO; `/dms` é placeholder explícito e o schema não tem conversa 1:1 |
| Impact | high | fecha a última grande lacuna visível do produto (mensagens diretas) com escopo por org |
| Confidence | high | schema, tenancy e padrões REST já existem; contratos DB determinísticos |
| Effort | medium | 1 migration, 2 modelos, 1 repositório/trait, 4 handlers, 1 tela + cliente/i18n |
| Risk | medium | nova superfície de dados; mitigada por RLS, `organization_id` denormalizado e 403/422 testados |

## Escopo

- **In**: migration `dm_conversations`/`dm_messages`; modelos; `DmRepository`/`PgDmRepository`; rotas `/api/v1/dms`; UI `/dms`; i18n pt-BR; 6 contratos DB + piso `dms`; sonda de browser Alice/Bob + axe.
- **Out**: realtime/WebSocket, anexos, contagem/estado de não lidos, exclusão/edição de mensagens, DMs em grupo, busca em DMs, notificações, alteração de RBAC.

## Fundamentação

`go` porque o contrato é pequeno, usa exclusivamente padrões já instalados (TenantTx, PgRepository, axum nest, cliente HTTP) e cada requisito tem teste associado. As alternativas (canal privado ou tabela sem conversa) pioram o modelo ou a idempotência. Sem esta fatia, o backlog P0 permanece aberto e a rota `/dms` continua inútil.
