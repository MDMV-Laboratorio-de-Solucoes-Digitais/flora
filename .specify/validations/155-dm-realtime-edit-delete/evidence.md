# Evidence - 155: realtime de edição/exclusão

Local, worktree `.specify/queue/worktrees/155-dm-realtime-edit-delete`, HEAD `bfdfba613b` + working tree, 2026-12-04.

| Passo | Ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `cargo fmt --all -- --check` | `FMT` exit 0 | PASS |
| 2 | `cargo clippy --workspace --all-targets -- -D warnings` | `Finished dev profile`; 0 errors | PASS |
| 3 | `cargo test -p flora-api --lib` | 60 passed, 0 failed; inclui `test_ws_direct_message_updated_round_trip`, `test_ws_direct_message_deleted_round_trip` | PASS |
| 4 | `bun run check` | 4921 files, 0 errors, 0 warnings | PASS |
| 5 | ESLint nos arquivos alterados | exit 0 | PASS |
| 6 | `bun run test:unit -- --run --project server` | 26 files, 122 tests passed | PASS |
| 7 | `bun run build` | build ok | PASS |
| 8 | E2E local com dois usuários | 4 passed (6.7m); Bob edita e exclui; Alice vê badge e remoção; 23 audits WCAG sem achados; `20-dm-realtime-edit-delete.png` | PASS |
| 9 | Checks remotos do PR | `[NV]` até push | `[NV]` |

## Observações

- Banco local reutilizado do 154; e2e setup reaplica seed e limpa DMs.
- `vite preview` do adapter-node não encontra `.svelte-kit/output/server`; servidor local via `node build/index.js` em 4173. CI usa `npm run preview`; `[NV]` até remoto.
- Nenhum token/senha impresso.