# Intake - 151: Contagem de não lidos em DMs

- **Slug**: `151-dm-unread` · **Criado**: 2026-12-03 · **Classificação**: `IMPLEMENTACAO`
- **Origem**: o ciclo 146 entregou DMs 1:1 (listar conversas, abrir, enviar, ler) e o ciclo 150 adicionou edição/exclusão do autor. Em nenhum dos dois há estado de leitura: a lista `/dms` não distingue uma conversa com mensagens novas de uma já lida, e não existe forma de marcar uma conversa como lida.
- **Demanda reformulada**: manter, por conversa e por participante, o instante da última leitura; expor `unread_count` em `GET /api/v1/dms`, contando apenas mensagens enviadas pelo par depois desse instante; e permitir que o ator marque a conversa como lida com `POST /api/v1/dms/{conversation_id}/read` (`204`). A UI `/dms` mostra um selo de não lidas e marca a conversa como lida quando o usuário a abre explicitamente.
- **Contrato REST fixo**:
  - `GET /api/v1/dms` — cada item de `conversations` passa a incluir `unread_count` (inteiro `>= 0`), calculado só com mensagens de `sender_id = par` e `created_at > last_read_at` do ator. Mensagens do próprio ator nunca contam. `last_read_at` nulo conta todas as mensagens do par.
  - `POST /api/v1/dms/{conversation_id}/read` — marca somente o ator como lido e responde `204` sem corpo; idempotente. Não-participante da mesma organização recebe `403`; conversa de outra organização ou inexistente recebe `404`.
- **Schema fixo**: migration `20261204000001_dm_read_state.sql` adiciona `participant_a_last_read_at` e `participant_b_last_read_at` (`TIMESTAMPTZ`, nulos) a `dm_conversations` e preenche as linhas existentes com `NOW()`. Conversas novas nascem com ambos nulos, o que significa "todas as mensagens do par ainda não lidas".
- **Escopo**: migration, modelo/DTO, consulta de listagem com subconsulta de contagem, novo método de repositório e rota `read`, 6 contratos DB, piso `dms 11 -> 17` (total `112 -> 118`), cliente `markDmRead`, selo na lista e marcação ao abrir explicitamente a conversa, e passo e2e com mensagem do Bob inserida por SQL.
- **Fora de escopo**: realtime/WebSocket, recibos de leitura visíveis ao par, anexos, DMs em grupo, notificações push/e-mail, "digitar…", mute/silenciar, ordenação por não lidas, paginação por cursor e mudanças de RBAC.
- **Evidência de código**:
  - `flora-core/src/repositories/dm_repository.rs:96-136` lista conversas com `LEFT JOIN LATERAL` da última mensagem, sem qualquer noção de leitura; `:67-94` busca por participante e `:32-64` faz get-or-create com lista explícita de colunas.
  - `flora-core/src/models/dm.rs:14-30` (`DmConversation`) e `:32-48` (`DmConversationSummary`) não têm campos de leitura nem `unread_count`.
  - `flora-api/src/routes/dms.rs:235-249` registra apenas `GET/POST /`, `GET/POST /{conversation_id}/messages` e `PATCH/DELETE .../{message_id}`; `:60-73` é o DTO de resumo sem `unread_count`.
  - `flora-core/src/migrations/sql/20261202000001_dm_conversations.sql:1-20` define `dm_conversations` sem colunas de leitura; a migration mais recente é essa, então `20261204000001` é a próxima na ordem.
  - `.github/workflows/rust.yml:113` fixa `dms 11`; `scripts/ci/check_gate_integrity.py:45` fixa `"dms": 11`; `AGENTS.md:143` documenta `dms 11` / `112 total`.
  - `apps/frontend/src/lib/api/dms.ts:32-40` define `DmConversation` sem contagem; `apps/frontend/src/routes/(app)/dms/+page.svelte:379-408` renderiza a lista sem selo; `selectConversation` (`:246-253`) e `loadMessages` (`:197-218`) são os pontos de abertura.
  - `apps/frontend/tests/e2e/seed-flow.e2e.ts:66` já limpa `dm_*` da org Acme; `:482` inicia o passo `7c` de ações do autor; há helper `runSql`.
- **Aberto**: nenhum bloqueio. A decisão de `clock_timestamp()` em vez de `NOW()` transacional é explicitada para que a marcação de leitura não fique anterior a mensagens inseridas na mesma transação.
