# Concept - 151: Contagem de não lidos em DMs

- **Slug**: `151-dm-unread` · **Criado**: 2026-12-03

## Opções

1. **Coluna de última leitura por participante + contagem SQL na listagem (recomendada)**
   - Migration `20261204000001_dm_read_state.sql` adiciona `participant_a_last_read_at`/`participant_b_last_read_at` (`TIMESTAMPTZ` nulos) e faz backfill das linhas existentes com `NOW()`.
   - `DmConversation` e `DmConversationSummary` ganham os campos; `list_for_user_in_tx` calcula `unread_count` com subconsulta correlacionada que filtra `sender_id = par`, `organization_id` e `created_at > last_read_at` do ator (nulo conta tudo).
   - `POST /api/v1/dms/{conversation_id}/read` faz lookup por `(organization_id, id)` (`404` se ausente/cross-org), confere participação (`403`) e atualiza só a coluna do ator com `clock_timestamp()`, respondendo `204`.
   - Frontend: `markDmRead`, `unreadCount` no modelo, selo na lista e marcação ao abrir explicitamente (`selectConversation`/`openConversation`), não na auto-seleção do `refresh`.
   - Custo: uma migration, dois campos de modelo, uma subconsulta, um método de repositório, um handler, 6 contratos, cliente/UI e um passo e2e. Sem dependência nova e sem realtime.
   - Efeito colateral aceito: o selo não se atualiza em tempo real; só reflete o estado no carregamento/abertura.

2. **Contador denormalizado `unread_count` em `dm_conversations`**
   - Incrementar no envio e zerar na leitura reduz o custo de leitura, mas exige que toda escrita (inclusive edição/futuras importações) mantenha o contador; concorrência e mensagens do próprio autor tornam a divergência provável. Rejeitada para 1:1 nesta fase.

3. **Tabela `dm_read_receipts` por mensagem**
   - Permite recibo por mensagem e por dispositivo, mas amplia schema, escrita e consultas muito além do requisito de "quantas novas na lista". Fica para uma fatia futura.

4. **Cálculo e persistência apenas no cliente**
   - `localStorage` com último id lido por conversa não tem autoridade entre dispositivos, não sobrevive à limpeza de dados e não pode ser verificado por contrato. Rejeitada.

5. **WebSocket empurrando contagens**
   - Resolveria atualização ao vivo, mas o escopo exclui realtime; a lista já é recarregada ao entrar/abrir. Rejeitada.

## Recomendação

Opção 1. É a menor mudança persistida e verificável: uma migration aditiva com backfill seguro, uma subconsulta que usa o índice existente de `dm_messages (conversation_id, created_at)`, uma rota de escrita idempotente e um selo de UI. A separação entre lookup por organização (`404`) e participação (`403`) atende ao contrato sem revelar conversas de outra organização, e o uso de `clock_timestamp()` evita que a leitura fique no passado em relação a uma mensagem inserida na mesma transação.

## Escopo e apetite

- **Apetite**: medium — migration, modelo/DTO, consulta de contagem, rota `read`, 6 contratos DB, cliente/UI, selo e e2e. Sem realtime, sem notificações e sem mudança de RBAC.
- **In**: migration com backfill; `unread_count` em `GET /dms`; `POST /dms/{id}/read` (`204`, `403`, `404`); piso `dms 11 -> 17` e total `112 -> 118`; selo e marcação ao abrir; e2e com mensagem do Bob via SQL.
- **Fora de escopo**: realtime, recibo visível ao par, badge no menu, push/e-mail, mute, arquivamento, DMs em grupo, anexos e redesign.
- **Trade-offs**: a contagem é calculada a cada listagem em vez de mantida; para o volume de DMs 1:1 e o índice existente, isso é aceitável e elimina risco de contador divergente. O selo só some após a abertura explícita, o que mantém a informação visível ao entrar na tela e torna o comportamento determinístico no e2e.
