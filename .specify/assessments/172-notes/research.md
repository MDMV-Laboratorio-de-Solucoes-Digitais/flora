# Research - 172

## Modelo de dados

1. **Nota em workspace (escolhida)**: mesma forma de `tasks` (`organization_id` + `workspace_id` + autor), com `is_deleted` para exclusão suave. Reaproveita guards `ensure_workspace_in_org_in_tx` e o padrão `TenantTx::executor`.
2. Nota apenas por organização: rejeitada; o produto organiza o trabalho por workspace.
3. Tabela de documentos com versões/CRDT: rejeitada pelo não-objetivo "sem CRDT pesado".

## Renderização

- Biblioteca markdown nova (ex.: `marked`) adicionaria dependência e superfície de XSS.
- **Escolhida**: `renderMarkdown` mínimo no frontend, escapando `& < > "` **antes** de aplicar negrito/itálico/código/títulos/listas, com teste unitário de injeção (`<script>` vira texto). Sem links nem HTML cru, portanto sem `{@html}` de conteúdo não escapado.

## Limites

- Título 1–255, conteúdo ≤ 50.000 caracteres (CHECK no banco + validação de rota).
- Listagem por workspace, ordenada por `updated_at DESC`.
