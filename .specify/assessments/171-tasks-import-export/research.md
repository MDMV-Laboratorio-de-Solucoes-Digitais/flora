# Research - 171

## Formato

1. **JSON (export/import)**. Trivial com `serde_json`, mas ruim para planilha, que é o caso de uso real de tarefas.
2. **CSV (escolhido)**. Formato esperado por planilhas; precisa de quoting RFC 4180 para descrição com vírgula/quebra de linha.

## Parser

1. **Nova dependência `csv`**. Correta e madura, mas adiciona um crate ao grafo e ao cargo-vet por um formato simples.
2. **Parser mínimo próprio (escolhido)**. `flora-core/src/utils/csv.rs` com serialização por campo e parser de aspas/`""`/CRLF, coberto por testes unitários. Subconjunto documentado: sem comentários, sem `;`, sem BOM especial (BOM é removido no início).

## Contrato da API

- Export: `GET /api/v1/tasks/export?workspace_id=` → `text/csv` com `id,title,description,status,assignee_id,created_at,updated_at` das tarefas ativas do workspace (org da sessão, guard de member + workspace).
- Import: `POST /api/v1/tasks/import` multipart (`workspace_id` + `file`) → cria tarefas válidas; retorna `{imported, skipped, errors:[{line,message}]}`. Colunas reconhecidas por cabeçalho: `title` (obrigatória), `description`, `status` (`Todo|InProgress|Done|Archived`; default Todo).
- Sem atribuído no import v1 (evita resolução de e-mail/usuário e vazamento entre orgs).
