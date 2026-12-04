# Test roadmap — PR #519 UI antes/depois

**Escopo:** evidência visual dos ciclos 148/149/150; nenhum comportamento novo.

## Pré-condições
- PostgreSQL 18 isolado (`127.0.0.1:55432`), API `127.0.0.1:3000`.
- `dev-seed.sql`, `scripts/dev-smoke-session.sql`, sessão de Alice selecionada para Acme.
- Conversas Alice↔Bob e Alice↔Carol; uma mensagem da Alice editada.
- Builds: `github/main@dc72b38` em `:4181` e `github/dev@eb098a9` em `:4180`.

## Passos
1. `/tasks`, sidebar expandida → capturar `01`.
2. Recolher a sidebar → capturar `02`.
3. `/dms`, selecionar Bob → capturar `03`.
4. Editar a primeira mensagem da Alice → capturar `04`; cancelar.
5. Excluir a primeira mensagem → capturar `05`; cancelar.
6. Digitar "rascunho para o Bob" e trocar para Carol → capturar `06`.
7. Repetir 1–6 no build antes e no depois, com o mesmo viewport.

## Critério
- Antes não mostra o item de DMs, ações, selo nem limpeza de rascunho.
- Depois mostra todos; a captura não pode ser alterada por script de página.
- Sem dados reais/sensíveis; os nomes e e-mails vêm do seed.
