# Evidence — PR #519 UI antes/depois

**Data:** 2026-12-04 · **Superfície:** UI real (`/tasks` e `/dms`), Chromium headless.

## Pré-condições

- PostgreSQL 18 isolado em `127.0.0.1:55432`; migrations aplicadas pela API.
- `dev-seed.sql` + `scripts/dev-smoke-session.sql`; sessão de Alice selecionada para Acme.
- Conversas de Alice com Bob e Carol, com mensagem editada (`updated_at > created_at`).
- Dois builds SvelteKit: `github/main@dc72b38` na porta 4181 (antes) e `github/dev@eb098a9` na 4180 (depois), ambos falando com a mesma API em `127.0.0.1:3000`.
- `storageState` com o mesmo token pós-seleção de organização para as duas origens.

## Passos

| # | Ação | Resultado esperado | Captura |
|---|---|---|---|
| 1 | Abrir `/tasks` com sidebar expandida | Antes sem "Mensagens diretas"; depois com o item | `01-sidebar-{before,after}.png` |
| 2 | Recolher a sidebar | Antes sem ícone de DMs; depois com ícone | `02-sidebar-collapsed-{before,after}.png` |
| 3 | Abrir `/dms` e selecionar Bob | Antes sem Editar/Excluir/selo; depois com ações nas mensagens da Alice e selo `editada` | `03-conversation-{before,after}.png` |
| 4 | Clicar em Editar na primeira mensagem da Alice | Textarea inline + Salvar/Cancelar | `04-inline-edit-after.png` |
| 5 | Cancelar e clicar em Excluir | Painel de confirmação com Confirmar exclusão/Cancelar | `05-delete-confirm-after.png` |
| 6 | Digitar "rascunho para o Bob", trocar para Carol | Antes mantém o texto no composer; depois limpa | `06-draft-switch-{before,after}.png` |

Todas as capturas foram geradas por Playwright contra o app real; nenhum DOM foi alterado para simular estado. Dados pessoais são fictícios do seed.

**Inspeção:** as 10 capturas foram abertas e comparadas com o código de `main` e `dev`; ver README para os pares.
