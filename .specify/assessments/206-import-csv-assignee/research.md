# Research — 206 responsável no import CSV

Fontes primárias (código em dev@ad3660398, 2026-12-12):

- O loop de criação do CSV já resolve `assignee_id` por linha (spec 204: coluna opcional, UUID inválido pula a linha, guardas deduplicados + notify). Um valor vindo do formulário entra antes de `validate_import_row` e reusa todo o caminho — nenhuma regra nova.
- Semântica espelhada do JSON (spec 205): o valor do formulário é o *default* das linhas sem responsável; célula presente com UUID vence; célula com UUID inválido segue pulando a linha (o formulário não resgata linha malformada).
- Reescrever o CSV no cliente foi rejeitado na spec 205 (quoting/quebras embutidas); o campo multipart é a via segura — o servidor já faz parse estrutural.
- UUID inválido no campo do formulário: 422 `assignee_id must be a valid UUID`, espelhando o braço `workspace_id` do mesmo handler.
