# Feature Specification: 205 — Import Assignee Picker (UI)

**Feature Branch**: `feat/223-import-assignee-ui` · **Created**: 2026-12-12 · **Status**: In progress
**Decision**: `.specify/assessments/205-import-assignee-ui/decision.md` (`Veredito: go`)
**Constitution**: Flora · **Origin**: follow-up nomeado da spec 204 (PR #828, ciclo 222)

## Goal

Na página de tarefas, quem importa JSON pode escolher um responsável; os itens sem
`assignee_id` são importados com esse responsável, sem editar o arquivo.

## Requirements

- **FR-001**: Seletor rotulado de responsável no import (opções de `assigneeOptions`; vazio = nenhum), visível somente a quem pode escrever tarefas.
- **FR-002**: Na importação JSON, o id selecionado é injetado apenas nos itens sem a chave `assignee_id`; itens com o campo presente (inclusive `null`) são preservados verbatim.
- **FR-003**: Sem seleção, o payload JSON vai exatamente como hoje; o import CSV (arquivo) não muda — a coluna do arquivo segue sendo a fonte.
- **FR-004**: Nenhuma mudança de backend; guardas de autorização continuam os da spec 204.
