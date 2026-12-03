# Analyze - 150: Editar e excluir DMs do próprio autor

- **Data**: 2026-12-03 · **Modo**: read-only (análise de artefatos; nenhum gate executado)
- **Fonte**: `specs/150-dm-edit-delete/spec.md` × `plan.md` × `tasks.md` × assessment.

## Matriz de consistência

| FR | User story | Tarefas | Verificação |
|---|---|---|---|
| FR-001 (editar própria DM; `200`, conteúdo+`updated_at`) | US1 | T001, T002, T003, T004, T005 | Contrato de edição + PATCH 200 + e2e texto/selo |
| FR-002 (excluir própria DM; `204`, linha removida) | US2 | T001, T002, T003, T004, T005 | Contrato de exclusão + `COUNT(*) = 0` + e2e remoção |
| FR-003 (participante `403` → conversa/org `404` → autor `403`) | US3 | T001, T002, T003 | Contratos de não-autor, não-participante e fora da conversa |
| FR-004 (`trim` 1..10000; `422` sem mutação) | US1 | T002, T003 | Contrato de validação no `PATCH` |
| FR-005 (ações só do autor, editor inline, confirmação, selo) | US1, US2 | T004, T005 | `check`/`lint` + e2e + axe |
| FR-006 (5 contratos, piso 11/112, e2e, sem migration) | US1, US2, US3 | T003, T005, T006 | Contratos 11/11 + gate 112 + e2e |

- **Órfãos**: 0. T006/T007 são evidência/governança e não introduzem requisito novo.
- **Conflitos**: 0. A spec não pede nada que o plan não cubra e o plan não antecipa requisito fora da spec.
- **Ambiguidades**: 0 após fixar (a) edição como substituição do `content` aparado, (b) exclusão física, (c) `404` para mensagem fora da conversa do path e `403` para participante não-autor/não-participante, (d) selo derivado de timestamps.

## Guardas de tenancy e autorização

- `organization_id` vem da sessão (`require_org`) e entra em todas as queries; o corpo só carrega `content`.
- A participação é checada dentro da `TenantTx` antes de buscar a mensagem; um não-participante não consegue distinguir uma mensagem existente de inexistente.
- A busca é dupla-escopada (`organization_id`, `conversation_id`), então uma mensagem de outra conversa do mesmo autor retorna `404`.
- A comparação `sender_id == user_id` é a última guarda antes da mutação; `PATCH` e `DELETE` compartilham a ordem.
- Nenhuma rejeição escreve: o `UPDATE`/`DELETE` só ocorre depois de todas as guardas e validações.

## Schema e migração

- `dm_messages` já tem `content` (1..10000) e `updated_at`; não há migration nesta fatia.
- A exclusão é `DELETE` física, coerente com a ausência de `is_deleted`/tombstone; a FK de `dm_conversations` não é afetada.
- `dm_conversations.updated_at` não é tocado por edição/exclusão; o requisito fala apenas da mensagem.
- Nenhuma alteração em `messages`, `channels`, RBAC ou tabelas de notificação.

## Gate e lockstep

- `rust.yml` e `FLOORS["dms"]` passam de 6 para 11; o total dinâmico passa de 107 para 112.
- O oráculo `check_gate_integrity.py` descobre os testes ignorados por prefixo `contract::dms::db_`; os 5 nomes propostos começam com `db_` e caem no filtro.
- `AGENTS.md` deve acompanhar a mudança de piso para não documentar 107 enquanto o gate relata 112.
- Nenhum piso de `messaging`, `auth`, `websocket` ou outro leg muda.

## Frontend e acessibilidade

- As chaves i18n necessárias já existem (`chat.edit`, `chat.delete`, `chat.save`, `chat.cancel`, `chat.deleteConfirm`, `chat.edited`, `chat.editPlaceholder`, `error.editMessage`, `error.deleteMessage`), evitando drift de tradução.
- As ações usam `aria-label` por autor, o editor tem label e o status usa `aria-live`; o grupo de confirmação tem `role="group"`/label, seguindo o padrão do chat.
- O selo é derivado de `updatedAt !== createdAt`, sem alterar o contrato de `ApiDmMessage`.
- Trocar de conversa limpa o estado de edição/confirmação, evitando ação no `message_id` de outra thread.

## Riscos residuais planejados

- Exclusão física não deixa auditoria/restauração — aceito e explicitado como não-objetivo; uma necessidade futura exigirá migration e fatia própria.
- Edição não versiona conteúdo anterior — mesmo racional.
- Sem realtime, o par vê a edição/exclusão ao recarregar — fora de escopo.
- E2E depende de seletores acessíveis; os labels reutilizados já são usados no chat e no smoke atual.

## Veredito

**PASS (planejamento)** — requisitos completos e testáveis, sem conflito, sem migration e sem expansão de escopo. A implementação e os gates permanecem pendentes (T001..T007); `validate.md` está como esqueleto até T006.
