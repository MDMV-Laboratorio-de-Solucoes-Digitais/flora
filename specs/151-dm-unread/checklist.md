# Checklist - 151: Contagem de não lidos em DMs

## Completude

- [x] FR-001..FR-006 mapeados em user stories, tarefas e verificações (ver `analyze.md`).
- [x] A migration `20261204000001_dm_read_state.sql` está especificada com as duas colunas nulas e backfill `NOW()`.
- [x] `GET /api/v1/dms` inclui `unread_count` na spec, no plan e nos contratos propostos.
- [x] `POST /api/v1/dms/{conversation_id}/read` está especificado com `204`, `403` e `404`.
- [x] A ordem de checagem (org/id `404` → participação `403`) está explícita.
- [x] Os 6 contratos DB nomeados cobrem contagem por par, `NULL`/vazio, leitura do ator + idempotência, nova mensagem pós-leitura, não-participante e cross-org/inexistente.
- [x] O selo de UI, a chave i18n e a marcação ao abrir explicitamente estão descritos.
- [x] O passo e2e com mensagem do Bob inserida por SQL e reload está descrito.

## Clareza

- [x] "Não lida" é definida como mensagem do par com `created_at` posterior ao `last_read_at` do ator.
- [x] Mensagens do próprio ator são explicitamente excluídas da contagem.
- [x] `last_read_at` nulo significa todas as mensagens do par não lidas, não zero.
- [x] "Marcar como lida" é definido como atualizar só a coluna do ator com `clock_timestamp()`.
- [x] Cross-org/inexistente (`404`) é distinguido de não-participante da mesma org (`403`).
- [x] A auto-seleção do `refresh` não marca leitura; o clique explícito marca, mesmo no id já selecionado.

## Consistência

- [x] A spec está alinhada ao concept (colunas de leitura + contagem na listagem) e à decision (go, `IMPLEMENTACAO`, 324/3125).
- [x] O plan referencia os mesmos arquivos, métodos e linhas do research.
- [x] O plan não altera o trait `DmRepository` e mantém o handler `read` como método inerente.
- [x] O piso `dms 17` e o total `118` aparecem de forma idêntica em plan, tasks, roadmap e analyze.
- [x] A chave i18n nova (`dms.unreadCount`) é a única adição de tradução.

## Testabilidade

- [x] `unread_count` é verificável por contrato DB com duas sessões independentes.
- [x] `NULL`/conversa vazia são verificáveis sem UI.
- [x] A idempotência é observável por duas chamadas `204` e contagem inalterada.
- [x] `403` e `404` são distinguíveis por status e por ausência de mutação.
- [x] O e2e localiza o selo por label acessível e verifica persistência após reload.
- [x] A limpeza determinística de `dm_messages`/`dm_conversations` já existe e é reutilizada.

## Escopo e operação

- [x] Nenhum realtime, anexo, DM de grupo, push/e-mail ou mudança de RBAC está no escopo.
- [x] O rollback de código é revert do merge; a migration é aditiva e o rollback de schema é `DROP COLUMN` em janela própria.
- [x] Evidência de execução será anexada em `.specify/validations/151-dm-unread/evidence.md` por T007.
- [x] O validate permanece como esqueleto pendente até T007.
- [x] A release proposta é `0.27.0 -> 0.28.0` (MINOR), com changelog `feat(dms)`.
- [x] O ACR do ciclo será aberto/registrado em T007.
