# PR #519 — UI antes/depois (ciclos 148/149/150)

Capturas reais do app Flora, não mockups. Mesmo Postgres/API, mesma conta (`alice@acme.test`) e dados semeados; muda apenas o frontend.

| Par | Antes | Depois |
|---|---|---|
| Sidebar expandida (`/tasks`) | `01-sidebar-before.png` — sem "Mensagens diretas" | `01-sidebar-after.png` — item entre Arquivos e Notificações |
| Sidebar colapsada (`/tasks`) | `02-sidebar-collapsed-before.png` — sem ícone de DMs | `02-sidebar-collapsed-after.png` — ícone com nome acessível |
| Conversa de DM (`/dms`, Bob) | `03-conversation-before.png` — sem ações nem selo | `03-conversation-after.png` — Editar/Excluir nas mensagens da Alice e selo `editada` |
| Troca de conversa com rascunho | `06-draft-switch-before.png` — "rascunho para o Bob" permanece no composer da Carol | `06-draft-switch-after.png` — composer limpo |
| Edição inline | — | `04-inline-edit-after.png` |
| Confirmação de exclusão | — | `05-delete-confirm-after.png` |

**Antes:** `github/main@dc72b38`, frontend em `127.0.0.1:4181`.
**Depois:** `github/dev@eb098a9`, frontend em `127.0.0.1:4180`.
**Viewport:** 1366×900, Chromium headless via Playwright; API real e PostgreSQL 18 isolado.

**Política:** capturas de runtime continuam em `captures/` e são git-ignored. Estas 10 imagens são evidência curada de promoção, versionada em `screenshots/` por solicitação para o PR #519; ver a exceção explícita no `.gitignore`.
