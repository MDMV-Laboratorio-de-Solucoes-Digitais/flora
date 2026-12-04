# Evidence — 149: Rascunho de DM não vaza entre conversas

**Data/hora**: 2026-12-03 · **Base**: `github/dev@16eea768` · **Branch**: `feature/149-dm-draft-reset` · **Worktree**: `.specify/queue/worktrees/149-dm-draft-reset`.

**Ambiente local**: Rust `1.100.0` (pin do repo/CI: `1.98.1`), PostgreSQL `18.7` em container isolado `127.0.0.1:55432`, API em `3000`, preview em `4180`. Config Playwright temporária em `apps/frontend/node_modules/.flora-149/playwright.config.mjs` (ignorada, não commitada). O `static/config.js` versionado aponta para `http://localhost:3000`, por isso a API ficou em 3000; a porta 4173 estava ocupada por outro workspace.

## Reprodução e correção

- **Pré-correção** (`apps/frontend/src/routes/(app)/dms/+page.svelte`): `selectConversation` (linhas 114–119), `openConversation` (121–150) e o auto-select de `refresh` (103–106) alteravam `selectedConversationId` **sem** limpar `draft`; `draft` só era zerado no envio bem-sucedido da mesma conversa (174). Texto digitado para o peer A permanecia no composer ao abrir/selecionar o peer B.
- **Correção**: helper `setSelectedConversation(nextId)` no-op quando o id é o mesmo; caso contrário atualiza a seleção e zera `draft`. Usado em `refresh`, `selectConversation` e `openConversation`. Envio falho e no-op da mesma conversa preservam o rascunho.

| # | Ação | Saída observada | Resultado | Captura |
|---|---|---|---|---|
| 1 | `bun run check` | `COMPLETED 4920 FILES 0 ERRORS 0 WARNINGS` | PASS | — |
| 2 | `bun run lint` | Prettier limpo; ESLint sem issues | PASS | — |
| 3 | `bun run test:unit -- --run --project server` | 26 arquivos / 117 testes | PASS | — |
| 4 | `bun run build` | SSR + client ok; adapter-node `done` | PASS | — |
| 5 | Playwright alvo (`seed.setup`, `search.e2e` ×2, `seed-flow.e2e`) | **4 passed (3.1m)**; seed-flow 1.9m | PASS | — |
| 5a | Passo 7b do `seed-flow` | Caminho de abertura (Bob → Carol): `rascunho bob` digitado, Carol aberta → composer `''` e botão enviar desabilitado. Caminho de clique (Carol → Bob): `rascunho carol` digitado, Bob clicado na lista → composer `''`. Preservação na mesma conversa: `rascunho bob` digitado e Bob clicado de novo → composer `'rascunho bob'` | PASS | `16-dms-draft-reset.png` (composer vazio após abrir Carol) |
| 5b | `auditAccessibility(page, '/dms (conversation selected)')` | `WCAG 2.2 AA em /dms (conversation selected): sem achados` | PASS | — (axe sobre o estado selecionado; não vinculado à captura 16) |
| 6 | `python3 scripts/ci/check_gate_integrity.py` | `PASS`, 12 legs / 107 contratos | PASS | — |
| 7 | `python3 scripts/ci/check_deploy_workflows.py` | `PASS` | PASS | — |
| 8 | `cargo fmt --all -- --check` | exit 0 | PASS | — |
| 9 | `git diff --check` | exit 0 | PASS | — |

## Notas de execução

- O teste existente de lista vazia de DMs passou a limpar `dm_messages`/`dm_conversations` da org Acme no início, mantendo reexecuções determinísticas.
- O fluxo `refresh` não tem botão na UI; FR-003 é coberto por inspeção + helper compartilhado, não por um passo e2e dedicado. O e2e cobre `openConversation` e `selectConversation`, que usam o mesmo helper.
- O passo 7b do e2e cobre explicitamente os três caminhos: abertura (Bob → Carol), clique na lista (Carol → Bob) e preservação na mesma conversa (clique repetido em Bob), sem enviar mensagem.
- Captura do composer vazio: `16-dms-draft-reset.png`, tirada no passo 7b logo após abrir Carol (composer `''` e botão enviar desabilitado); emitida apenas quando `E2E_SCREENSHOT_DIR` está definido. O restante do smoke mantém as capturas existentes.
- **[NV]**: CI remoto no head do PR, ACR independente, promoção e deploy.
