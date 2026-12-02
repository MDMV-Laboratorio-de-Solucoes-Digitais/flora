# Intake - 146: DMs 1:1 por organização

- **Slug**: `146-dms` · **Data**: 2026-12-02 · **Classificação**: `IMPLEMENTACAO`
- **Origem**: `OBJETIVO.md`, item P0 "DMs básicos". Hoje `/dms` apenas declara indisponibilidade (`apps/frontend/src/routes/(app)/dms/+page.svelte` + chaves `dms.unavailable*` em `pt-BR.ts`).
- **Objetivo**: entregar a fatia REST de conversas diretas 1:1 escopadas por organização: listar conversas, obter-ou-criar com membro da org, enviar/listar mensagens somente para participantes, com UI `/dms` utilizável.
- **Contrato REST**:
  - `GET /api/v1/dms` — lista conversas do usuário (nome/avatar do par, último preview e horário).
  - `POST /api/v1/dms {user_id}` — get-or-create do par ordenado; `422` para self ou não-membro.
  - `GET /api/v1/dms/{id}/messages?limit` — default 50, clamp 100, ascendente; `403` para não-participante.
  - `POST /api/v1/dms/{id}/messages {content}` — `201`; `422` para conteúdo vazio.
- **Fora desta fatia**: realtime/WebSocket, anexos, contagem de não lidos, exclusão/edição.
- **Testes exigidos**: 6 contratos DB (criação idempotente; escopo por participante; envio+listagem; self/não-membro rejeitados; não-participante 403; conteúdo >10k rejeitado), sonda de browser com Alice/Bob + axe, gates de frontend.
