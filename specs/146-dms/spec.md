# Spec - 146: DMs 1:1 por organização

## Requisitos funcionais

- **FR-001 — Listar conversas**: `GET /api/v1/dms` retorna as conversas do usuário autenticado na organização da sessão, cada uma com nome e avatar do par, prévia da última mensagem e horário da última atividade, ordenadas por atividade decrescente.
- **FR-002 — Obter ou criar DM**: `POST /api/v1/dms {user_id}` normaliza o par (`min`/`max` de UUID) e retorna a conversa existente ou cria uma nova com `organization_id` da sessão; exigir que `user_id` seja membro da organização.
- **FR-003 — Mensagens escopadas a participantes**: `GET /api/v1/dms/{id}/messages?limit` retorna mensagens da conversa em ordem ascendente, com `limit` default 50 e clamp 100; `POST /api/v1/dms/{id}/messages {content}` cria mensagem do usuário autenticado e retorna `201`. Apenas participantes da conversa acessam.
- **FR-004 — Rejeições 422**: `POST /dms` com `user_id` igual ao próprio usuário ou de não-membro retorna `422`; `POST /dms/{id}/messages` com `content` vazio/só espaços ou acima de 10000 caracteres retorna `422`.
- **FR-005 — Não-participante 403**: usuário da mesma organização que não é participante da conversa recebe `403` em `GET/POST /dms/{id}/messages`; UUID inexistente ou de outra organização não vaza conteúdo.
- **FR-006 — UI `/dms` utilizável**: a página lista conversas com par/prévia/horário, permite iniciar DM escolhendo um membro da org, abrir a conversa, ler o histórico e enviar mensagem, com estados de vazio/erro/carregando, em pt-BR e acessível (labels, foco, axe sem violações críticas).

## Cenários de aceite

1. Alice abre DM com Bob duas vezes: mesma conversa (idempotente, FR-002).
2. Alice envia "oi" e lista: mensagem aparece uma vez, ascendente (FR-003).
3. Alice tenta DM consigo mesma: 422 (FR-004).
4. Carol (não participante) abre a conversa Alice/Bob: 403 (FR-005).
5. `/dms` carrega sem erros de console, lista a conversa e envia mensagem pelo navegador (FR-006).

## Não-objetivos

Realtime/WebSocket, anexos, contagem ou estado de não lidos, exclusão/edição de mensagens, DMs em grupo, busca em DMs, notificações, mudanças de RBAC.

## Critérios de saída

6 contratos DB verdes, piso `dms: 6` no gate (107 total), sonda de browser Alice/Bob + axe sem violações críticas, gates de frontend verdes.
