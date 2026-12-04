# Evidence - 154: realtime de DMs

Local, worktree `.specify/queue/worktrees/154-dm-realtime`, HEAD `6fcad88096` + working tree, 2026-12-04.

| Passo | Ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `cargo fmt --all -- --check` | `FMT_OK` | PASS |
| 2 | `cargo clippy --workspace --all-targets -- -D warnings` | `Finished dev profile`; 0 errors (only pre-existing unused-dependency warnings, not denied) | PASS |
| 3 | `cargo test -p flora-api --lib` | 58 passed, 0 failed; inclui `test_ws_subscribe_dm_round_trip`, `test_ws_dm_subscribed_round_trip`, `test_ws_new_direct_message_round_trip` | PASS |
| 4 | `bun run check` | 4921 files, 0 errors, 0 warnings | PASS |
| 5 | `bunx eslint` nos arquivos alterados | exit 0 após os ajustes de lint | PASS |
| 6 | `bun run test:unit -- --run --project server` | 26 files, 120 tests passed | PASS |
| 7 | `bun run build` | build ok (adapter-node) | PASS |
| 8 | E2E completo com dois usuários (`env -u CI`, API/web locais) | 4 passed (5.5m); seed setup mintou Alice e Bob; `19-dm-realtime.png` capturado; 23 auditorias WCAG sem achados | PASS |
| 9 | Checks remotos do PR | `[NV]` até o push e a observação ao vivo | `[NV]` |

## Observações

- O ambiente local tinha `PGPORT=55432` e um banco `flora` com migration antiga modificada; o banco de teste foi recriado (`dropdb/createdb`) e a API subiu com `FLORA_DATABASE__POSTGRES_URL=postgres://postgres:postgres@127.0.0.1:5432/flora`. Isso é estado de máquina, não mudança de código.
- O `vite preview` do adapter-node não encontra `.svelte-kit/output/server`; para o teste local o servidor de produção foi iniciado com `node build/index.js` em `127.0.0.1:4173`. O CI usa `npm run build && npm run preview` no mesmo config; `[NV]` até o run remoto.
- Nenhum token/senha é impresso neste relatório.
