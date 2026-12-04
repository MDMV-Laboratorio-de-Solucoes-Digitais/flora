# Concept - 150: Editar e excluir DMs do próprio autor

- **Slug**: `150-dm-edit-delete` · **Criado**: 2026-12-03

## Opções

1. **`PATCH`/`DELETE` in-place com guarda de autor (recomendada)**
   - Adicionar `find_message_in_tx`, `update_message_in_tx` e `delete_message_in_tx` ao `PgDmRepository`, sempre escopados por `organization_id` e `conversation_id`.
   - No handler: participação da conversa (`403`) → mensagem no path (`404`) → autor (`403`); edição faz `trim`, valida 1..10000 (`422`) e atualiza `content` + `updated_at = NOW()`; exclusão remove a linha e responde `204`.
   - Frontend: `editDmMessage`/`deleteDmMessage` no cliente; na página, ações inline apenas quando `message.senderId === currentUserId()`, editor com Salvar/Cancelar, confirmação de exclusão, selo "editada" derivado de `updatedAt !== createdAt` e erro em `role="alert"`.
   - Custo: dois handlers, três métodos de repositório, cinco contratos e estados de UI; sem migration, sem dependência nova.
   - Efeito colateral aceito: exclusão é física e irreversível; não há tombstone nem histórico de edição nesta fatia.

2. **Soft delete com `is_deleted`**
   - Adicionar coluna e migration, filtrar em todas as leituras e decidir retenção. Preserva auditoria, mas exige migration (fora do DoD), amplia o modelo e deixa lixo visível em consultas que esqueçam o filtro.

3. **Janela de edição temporária**
   - Permitir edição só por N minutos. Reduz abuso, mas adiciona política, relógio, erros e testes de borda sem requisito de produto; o autor ainda não conseguiria remover uma mensagem antiga.

4. **Ações apenas no cliente**
   - Esconder a mensagem localmente sem API. Não corrige o lado do par, não sobrevive a reload e não tem autorização; rejeitada.

## Recomendação

Opção 1. É a menor mudança que entrega correção e remoção reais, reusa o schema existente e os padrões de tenancy/erro do módulo, e tem verificação determinística nos contratos DB e no e2e. A ordem de checagem preserva a confidencialidade: quem não participa recebe `403` antes de qualquer consulta de mensagem; uma mensagem de outra conversa do mesmo autor recebe `404`.

## Escopo e apetite

- **Apetite**: medium — dois handlers, métodos de repositório, cinco contratos DB, dois métodos de cliente, estados de edição/exclusão na página e um passo e2e. Sem migration.
- **In**: endpoints `PATCH`/`DELETE`; escopo de organização/conversa/autor; validação 1..10000 com `trim`; exclusão física; 5 contratos DB; piso `dms 6 -> 11` e total `107 -> 112`; UI de ações do autor com selo; e2e enviar → editar → excluir; evidência/validação/release.
- **Fora de escopo**: realtime, não lidos, anexos, DMs em grupo, migration, tombstone, histórico de edições, janela de edição, moderação, exclusão seletiva por lado e mudanças de RBAC.
- **Trade-offs**: exclusão física não deixa rastro; edição não versiona conteúdo anterior. Ambos são aceitáveis para DMs 1:1 nesta fase e podem ser revisitados com uma migration futura se houver requisito de auditoria. O selo "editada" é derivado de timestamps em vez de um campo novo, evitando mudança de contrato.
