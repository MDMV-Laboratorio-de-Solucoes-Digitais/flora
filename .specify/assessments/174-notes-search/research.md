# Research - 174

## Como o FTS existente funciona

- Colunas `search_tsv` geradas com `to_tsvector('simple', …)` normalizando `- . _` para espaço, + índice GIN parcial `WHERE is_deleted = false` (`20261116000004_search_fts_separator_normalization.sql`).
- A rota monta um CTE `q` com `websearch_to_tsquery`/`plainto_tsquery`, consulta cada entidade com `search_tsv @@ q.tsq`, ranqueia por `ts_rank_cd` e junta tudo ordenando por rank/data.
- O filtro `type` é uma lista separada por vírgula (`message`, `task`, `file`).

## Decisão

Replicar exatamente o padrão para `notes` (título + conteúdo, `is_deleted = false`), adicionar `include_notes` e o tipo `note`, e o label no frontend. Sem novo motor, sem Meilisearch.

## Riscos

- Piso `search` sobe de 8 para 9 ao adicionar o contrato; atualizar workflow, gate e AGENTS.
- Notas grandes: o snippet é truncado como nas demais entidades.
