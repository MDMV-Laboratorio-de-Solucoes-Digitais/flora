# Checklist - 152: Total de não lidos na navegação

## Completude

- [x] FR-001..FR-008 mapeados em user stories, tarefas e verificações (ver `analyze.md`).
- [x] O contrato `GET /api/v1/dms/unread-count` está especificado com autenticação, organização, resposta `{ unread_count }` e semântica de soma.
- [x] A query `total_unread_for_user_in_tx` está descrita com o mesmo predicado da listagem e cast `::bigint`.
- [x] A ausência de migration está explícita; o schema de 151 é reutilizado.
- [x] A rota estática `/unread-count` é registrada antes de `/{conversation_id}/...`.
- [x] O store `DmUnreadStore.svelte.ts` está especificado com `count`, `refresh` e `setFromConversations`, incluindo invalidação de respostas antigas.
- [x] O selo no item de DMs está descrito para sidebar aberta e recolhida, com rótulo acessível.
- [x] A sincronização em `/dms` após `refresh`, `markConversationRead` e `openConversation` está descrita.
- [x] A chave i18n `dms.unreadCountTotal` = `'Não lidas no total: {count}'` é a única adição.
- [x] Os 2 contratos DB nomeados cobrem soma entre conversas, exclusão das próprias, zero após leitura, isolamento e idempotência.
- [x] O passo e2e cobre selo total fora de `/dms`, clique/leitura, ausência e persistência após reload.

## Clareza

- [x] "Total de não lidas" é definido como soma das mensagens do par com `created_at` posterior ao `last_read_at` do ator em todas as conversas da organização.
- [x] Mensagens do próprio ator são explicitamente excluídas da soma.
- [x] `last_read_at` nulo significa todas as mensagens do par não lidas, não zero.
- [x] Ator sem conversas ou sem mensagens do par recebe `0`.
- [x] O total é escopado por sessão/organização; não há parâmetro de usuário no cliente.
- [x] Falha de fetch/marcação é definida como não fatal (warn no layout, contagem preservada na página).
- [x] O selo recolhido inclui o total no nome acessível do botão e tem `aria-label` próprio; o e2e usa correspondência exata.

## Consistência

- [x] A spec está alinhada ao concept (endpoint agregado + store) e à decision (go, `IMPLEMENTACAO`, 900/3125).
- [x] O plan referencia os mesmos arquivos, métodos e linhas do research.
- [x] O plan não altera o trait `DmRepository`, o DTO de listagem nem o schema.
- [x] O piso `dms 19` e o total `120` aparecem de forma idêntica em plan, tasks, roadmap, checklist e analyze.
- [x] `AGENTS.md` e `README.md` acompanham os pisos em lockstep.
- [x] A chave `dms.unreadCount` (por conversa, 151) permanece intacta; a nova chave é aditiva.
- [x] Nenhum artefato promete realtime, polling, anexos ou migration.

## Testabilidade

- [x] O total agregado é verificável por contrato DB com duas conversas independentes e um ator comum.
- [x] A exclusão das mensagens próprias é observável comparando o total de Bob e o de Alice.
- [x] Zero após leitura é observável por `POST /read` `204` seguido de `GET /unread-count` `0`.
- [x] A idempotência é observável por duas chamadas `204` e total inalterado.
- [x] O selo fora de `/dms` é observável por reload em `/tasks` antes de abrir a tela de DMs.
- [x] O selo recolhido é coberto pelo nome acessível do botão; a captura registra o estado aberto.
- [x] A persistência após reload é verificável com o passo e2e existente.

## Escopo e operação

- [x] Nenhum realtime, polling, anexo, DM de grupo, push/e-mail, mudança de RBAC ou migration está no escopo.
- [x] O rollback de código é revert do merge; não há schema/dados a reverter.
- [x] Evidência de execução será anexada em `.specify/validations/152-dm-nav-unread/evidence.md` por T006.
- [x] O validate permanece como esqueleto pendente até T006.
- [x] A release proposta é MINOR (`0.28.0 -> 0.29.0`), com changelog `feat(dms)`.
- [x] O ACR do ciclo será aberto/registrado em T006.
