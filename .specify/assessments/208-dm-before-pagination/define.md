# Define — 208 DM before pagination

## Problema
Conversas de DM com mais de 50 mensagens perdem o histórico na UI: a listagem inicial busca só as últimas 50 e não existe caminho para buscar as anteriores. A API já tem cursor forward (`after`); falta o espelho backward (`before`).

## Conceito
Cursor `before=<uuidv7>` exclusivo, espelhando `after`: retorna até `limit` mensagens imediatamente anteriores ao cursor, em ordem ascendente. `after`+`before` juntos são inválidos (422). Na UI, botão "carregar mensagens antigas" no topo da conversa, com prepend deduplicado e preservação do scroll.
