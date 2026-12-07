# Plan - 172

## Backend

1. Migração `20261207000003_notes.sql` (tabela + CHECKs + índice parcial + RLS).
2. `models/note.rs` e export em `models/mod.rs`.
3. `repositories/note_repository.rs` com métodos `*_in_tx`; export em `repositories/mod.rs`.
4. `routes/notes.rs` com guards (`require_member_in_tx`, `ensure_workspace_in_org_in_tx`), DTO e rotas; montar em `routes/mod.rs` sob `/api/v1/notes`.

## Frontend

5. `lib/api/notes.ts` (tipos e funções REST).
6. `lib/utils/markdown.ts` (escape primeiro; títulos, negrito, itálico, código, listas) + teste unitário de injeção.
7. `routes/(app)/notes/+page.svelte` (lista, formulário, preview, excluir) e link na sidebar; i18n pt-BR.

## Testes

8. `flora-tests/src/contract/notes.rs` (2 contratos: CRUD/validação e isolamento por org) + `contract/mod.rs`; leg `notes` no `rust.yml` com piso 2; FLOORS; AGENTS total 126 → 128.

## Riscos

- Migração nova: tabela isolada.
- Renderer: teste de injeção garante escape.
