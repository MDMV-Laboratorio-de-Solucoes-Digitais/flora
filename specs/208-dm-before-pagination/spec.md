# Spec 208 — DM before pagination

## Objetivo
Permitir buscar mensagens anteriores aocursor corrente na listagem de DMs, espelhando o cursor forward existente, e expor isso na UI com "carregar antigas".

## Requisitos
- FR-001: `GET /api/v1/dms/{conversation_id}/messages?before=<uuid>&limit=<n>` retorna até `n` mensagens com `id < before` (ids UUIDv7), imediatamente anteriores ao cursor, em ordem ascendente (`created_at`, `id`).
- FR-002: `before` inválido (não-UUID) → 422 `field=before`.
- FR-003: `before` combinado com `after` → 422 (cursores mutuamente exclusivos).
- FR-004: sem cursores, comportamento atual inalterado (últimas `limit`, default 50, clamp 1..100); `after` inalterado.
- FR-005: guardas idênticas às demais leituras (org da sessão, `begin_tenant`, participante → 403 senão); nenhuma migração.
- FR-006 (UI): botão no topo da conversa quando a página inicial veio cheia (`length >= 50`); clique busca a página anterior à primeira mensagem visível, faz prepend deduplicado por id, preserva a posição do scroll e some quando a página volta vazia/curta. Texto pt-BR via i18n.

## Não-objetivos
Typing indicators, reactions, reply em DM, paginação por offset, mudanças em canais.
