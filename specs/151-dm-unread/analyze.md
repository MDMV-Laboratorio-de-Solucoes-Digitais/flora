# Analyze - 151: Contagem de não lidos em DMs

- **Data**: 2026-12-03 · **Modo**: read-only (análise de artefatos; nenhum gate/código executado)
- **Fonte**: `specs/151-dm-unread/spec.md` × `plan.md` × `tasks.md` × assessment.

## Matriz de consistência

| FR | User story | Tarefas | Verificação |
|---|---|---|---|
| FR-001 (migration com colunas nulas + backfill `NOW()`) | US1 | T001, T002 | Migration em banco limpo/com linhas + contrato de `NULL` |
| FR-002 (`unread_count` só do par após `last_read_at`; `NULL` conta tudo) | US1 | T001, T002, T003 | `db_dm_unread_counts_peer_messages_only`, `..._null_last_read...`, `..._after_read...` |
| FR-003 (`POST /read` `204`, só o ator, idempotente, `clock_timestamp()`) | US2 | T002, T003, T004 | `db_dm_read_marks_actor_only_and_is_idempotent` |
| FR-004 (org/id `404` → participação `403`; sem mutação em rejeição) | US3 | T002, T003, T004 | `db_dm_read_forbidden_for_non_participant`, `db_dm_read_not_found_cross_org_or_unknown` |
| FR-005 (selo, `markDmRead`, marcação em clique explícito, `refresh` não marca) | US1, US2 | T005, T006 | `check`/`lint` + e2e selo → clique → reload |
| FR-006 (6 contratos, piso 17/118, e2e, sem realtime) | US1, US2, US3 | T004, T006, T007 | Contratos 17/17 + gate 118 + e2e |

- **Órfãos**: 0. T007 é evidência/governança e não introduz requisito novo.
- **Conflitos**: 0. A spec não pede nada que o plan não cubra; o plan não antecipa requisito fora da spec.
- **Ambiguidades**: 0 após fixar (a) `unread_count` como mensagens do par após o `last_read_at` do ator, (b) `NULL` = todas as mensagens do par, (c) leitura com `clock_timestamp()` só na coluna do ator, (d) `404` cross-org/inexistente antes de `403` de não-participante, (e) marcação só em abertura explícita.

## Findings (read-only)

1. **Colunas explícitas**: `find_or_create_in_tx` e `find_for_participant_in_tx` usam listas explícitas de colunas. O plan cobre a atualização em ambos e no novo `find_in_org_in_tx`; sem isso, o `FromRow` falharia em runtime. Nenhum achado bloqueante.
2. **Sem variante genérica de 404**: `Error` tem `MessageNotFound`, mas não um `DmConversationNotFound`. O plan reutiliza `Error::MessageNotFound(conversation_id)` para o `404` da rota `read`; é uma escolha de menor superfície, não um requisito de contrato. Achado não bloqueante de nomenclatura.
3. **Backfill x conversas novas**: a migration preenche as linhas existentes com `NOW()`; conversas novas ficam `NULL`. O contrato de `NULL` é testado separadamente, garantindo que a semântica não dependa do backfill. Achado coberto.
4. **`clock_timestamp()`**: o plan fixa `clock_timestamp()` em vez de `NOW()` transacional. Sem isso, uma mensagem inserida na mesma transação poderia continuar não lida. Achado coberto por FR-003 e pelo contrato de nova mensagem pós-leitura.
5. **Observabilidade do selo no e2e**: se a auto-seleção do `refresh` marcasse leitura, o selo sumiria antes da asserção. O plan separa `loadMessages` (sem marcar) de `selectConversation`/`openConversation` (marcam, inclusive no mesmo id). Achado coberto.
6. **Contrato de listagem é aditivo**: `unread_count` é um campo novo em `DmConversationSummaryResponse`; os 11 contratos existentes não assertam ausência de campos extras. Achado não bloqueante.
7. **Índice**: a contagem usa `idx_dm_messages_conversation_created`; não há necessidade de índice novo para o volume 1:1. Achado coberto.

## Guardas de tenancy e autorização

- `organization_id` vem da sessão (`require_org`) e entra em todas as queries, inclusive no `UPDATE` de leitura.
- `find_in_org_in_tx` busca por `(organization_id, id)` sem filtro de participante; ausência vira `404`, cobrindo cross-org e UUID inexistente sem revelar existência em outro tenant.
- Só depois o handler compara `participant_a`/`participant_b` com o ator e devolve `403` quando não participa.
- O `UPDATE` final é escopado por organização e participante; uma rejeição anterior não escreve.
- A listagem continua restrita a `(participant_a = user OR participant_b = user)`, então conversas alheias não aparecem.

## Schema e migração

- Duas colunas `TIMESTAMPTZ` nulas em `dm_conversations`; nenhuma mudança em `dm_messages`, índices, constraints ou RLS.
- Backfill com `NOW()` apenas nas linhas existentes; conversas novas permanecem `NULL` por definição.
- A migration é aditiva; o rollback de schema (se necessário) é `DROP COLUMN` em janela própria, separado do revert de código.

## Gate e lockstep

- `rust.yml` e `FLOORS["dms"]` passam de 11 para 17; o total dinâmico passa de 112 para 118.
- O oráculo descobre os testes ignorados por prefixo `contract::dms::db_`; os 6 nomes propostos começam com `db_` e caem no filtro.
- `AGENTS.md` deve acompanhar para não documentar 112 enquanto o gate relata 118.
- Nenhum piso de `auth`, `messaging`, `websocket` ou outro leg muda.

## Frontend e acessibilidade

- `unread_count` é mapeado para `unreadCount`; conversas novas no cliente usam `0`.
- O selo tem número e `aria-label` via `format('dms.unreadCount', { count })`; a chave nova é a única adição de i18n.
- `markDmRead` é best-effort: falha não substitui o erro da thread nem impede a exibição das mensagens.
- `refresh` não marca leitura; o clique explícito (mesmo no id já selecionado) e `openConversation` marcam, mantendo o comportamento determinístico.
- Nenhuma mensagem própria entra na contagem, então `sendMessage` não precisa mexer em `unreadCount`.

## Riscos residuais planejados

- Sem realtime, o selo só muda ao recarregar/abrir; aceito como não-objetivo.
- Sem recibo visível ao par, o remetente não sabe quando a mensagem foi lida; fora de escopo.
- A leitura é por conversa, não por mensagem; suficiente para "quantas novas".
- O e2e depende de fixture SQL porque o Bob não tem sessão no teste; o helper `runSql` já existe.
- A migration é irreversível em produção sem janela de `DROP COLUMN`; o rollback documentado cobre código e dados de teste.

## Veredito

**PASS (planejamento)** — requisitos completos e testáveis, sem conflito, sem realtime e com migration aditiva claramente delimitada. A implementação e os gates permanecem pendentes (T001..T007); `validate.md` será preenchido por T007.
