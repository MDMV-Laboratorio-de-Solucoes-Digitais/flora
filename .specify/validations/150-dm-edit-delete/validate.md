# Validate - 150: Editar e excluir DMs do próprio autor

- **Data**: 2026-12-03 · **Veredito**: go
- **Status**: PASS local; `[NV]` CI remoto no head do PR, ACR independente e promoção `dev -> main`.
- **Escopo**: FR-001..FR-006 (PATCH/DELETE autorais, escopo de participante/conversa, validação, UI, 5 contratos DB, e2e).
- **Evidência**: `.specify/validations/150-dm-edit-delete/evidence.md`, `test-roadmap.md` e `captures/17-dm-message-actions.png`.

## Gates executados

| Gate | Resultado |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | 0 errors |
| `cargo test --workspace` | 148 passed / 113 ignored |
| `contract::dms::db_` | 11/11 passed |
| Full DB suite (`--ignored`) | 112/112 passed |
| `bun run check` | 4920 arquivos, 0 erros/0 warnings |
| `bun run lint` | Prettier + ESLint limpos |
| `bun run test:unit -- --run --project server` | 26 arquivos / 117 testes |
| `bun run build` | SSR + client ok |
| Playwright alvo | 4 passed (4.7m); `/dms (message actions)` sem achados axe |
| `check_gate_integrity.py` | PASS, 12 legs / 112 contratos |
| `check_deploy_workflows.py` | PASS |

## Riscos residuais

- Exclusão é hard delete, sem tombstone/histórico; a UX não mostra “mensagem excluída” para o peer.
- A edição atualiza `updated_at` e o selo “editada”; não reordena a conversa por atividade.
- Controles de autor só aparecem para o próprio usuário; o backend reforça 403/404.
- **[NV]**: CI remoto, ACR, promoção e deploy.

## Rollback

Revert do merge em `dev`; sem migration/dados.
