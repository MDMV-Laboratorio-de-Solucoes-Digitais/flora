# Evidence — 150: Edição e exclusão de DMs pelo autor

**Data/hora**: 2026-12-03 · **Base**: `github/dev@2e9ac0d` · **Branch**: `feature/150-dm-edit-delete` · **Worktree**: `.specify/queue/worktrees/150-dm-edit-delete`.

**Ambiente local**: Rust `1.100.0` (pin do repo/CI: `1.98.1`), PostgreSQL `18.7` isolado em `127.0.0.1:55432`, API `3000`, preview `4180`. Config Playwright temporária em `apps/frontend/node_modules/.flora-150/` (ignorada, não commitada). A porta 4173 estava ocupada por outro workspace; `static/config.js` aponta para `http://localhost:3000`, então a API ficou em 3000.

| # | Ação | Saída observada | Resultado | Captura |
|---|---|---|---|---|
| 1 | `cargo fmt --all -- --check` | exit 0 | PASS | — |
| 2 | `cargo clippy --workspace --all-targets -- -D warnings` | 0 errors (29 advisories de deps não usadas) | PASS | — |
| 3 | `cargo test --workspace` | 148 passed / 113 ignored (13 suites) | PASS | — |
| 4 | `cargo test -p flora-tests 'contract::dms::db_' -- --ignored --test-threads=1` | **11 passed** | PASS | — |
| 5 | `cargo test -p flora-tests -- --ignored --test-threads=1` | **112 passed** (full DB suite) | PASS | — |
| 6 | `bun run check` | 4920 arquivos, 0 erros/0 warnings | PASS | — |
| 7 | `bun run lint` | Prettier limpo; ESLint sem issues | PASS | — |
| 8 | `bun run test:unit -- --run --project server` | 26 arquivos / 117 testes | PASS | — |
| 9 | `bun run build` | SSR + client ok | PASS | — |
| 10 | Playwright alvo (`seed.setup`, `search` ×2, `seed-flow`) | **4 passed (4.9m)** | PASS | — |
| 10a | Passo 7c: enviar, editar, selo `editada`, excluir com confirmação | mensagem editada visível com selo; após confirmar, texto ausente | PASS | `17-dm-message-actions.png` |
| 10b | `auditAccessibility(page, '/dms (message actions)')` | `WCAG 2.2 AA em /dms (message actions): sem achados` | PASS | — |
| 11 | `check_gate_integrity.py` | PASS, 12 legs / **112** contratos | PASS | — |
| 12 | `check_deploy_workflows.py` | PASS | PASS | — |

## Notas

- 5 contratos DB novos: edição pelo autor, 403 não-autor, 404 cross-conversation, exclusão pelo autor (hard delete), 403 não-participante. Floor `dms 6 -> 11`; total `107 -> 112`.
- A edição atualiza `content` e `updated_at`; exclusão é hard delete, sem tombstone/migration. Ações em voo são ignoradas se a conversa mudou; o preview é recalculado no cliente após edição/exclusão. Contratos cobrem 10.000 caracteres, DELETE/PATCH negativos por verbo e contagem pós-403.
- Controles de editar/excluir só aparecem para mensagens do próprio usuário; o backend reforça a autorização.
- **[NV]**: CI remoto no head do PR, promoção e deploy.

- **ACR**: r1 `needs_changes`; corrigido; r2 `correct`, sem blockers. Advisory P3 aceito (preview stale após early return).
