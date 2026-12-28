# Evidence — 230-factory-read-permission

**Data:** 2026-12-28 · **Worktree:** `.specify/queue/worktrees/230-factory-read-permission` · **Branch:** `feature/230-factory-read-permission` · **Base:** `origin/dev@c164ec74c` (PR #996 `dev → main` em fila SWE).

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `cargo fmt --all -- --check` | sem saída (rc 0) | PASS |
| 2 | `cargo test -p flora-core models::role` | `7 passed, 72 filtered out (2 suites)` | PASS |
| 3 | `cargo clippy --workspace --all-targets -- -D warnings` | `Finished dev profile` rc 0 (apenas warnings de manifest pré-existentes) | PASS |
| 4 | `cargo test --workspace` | rc 0; flora-core 110, flora-api 57, flora-tests 43 passed/181 ignored, 0 failed | PASS |
| 5 | `psql -v ON_ERROR_STOP=1 -1 -f flora-core/src/migrations/sql/20261228000001_factory_read_permission.sql` (DB local seedado; PG 18.3) | 1ª execução `UPDATE 1`; 2ª execução `UPDATE 0`; `Admin|t` (`factory:read`), `Member`/`Viewer` sem a permissão | PASS |
| 6 | `cargo test -p flora-tests 'contract::rbac::db::db_' -- --ignored --test-threads=1` | `test result: ok. 7 passed; 0 failed` (wildcard expande 28 permissões canônicas; `FactoryRead` legado vira `factory:read`) | PASS |
| 7 | `bun run test:unit -- --run --project server` | 39 arquivos / 203 testes PASS (inclui `factory-jobs-server.test.ts` 12 e `factory-read-permission.test.ts` 2; `roles.test.ts` 28 opções) | PASS |
| 8 | `svelte-kit sync && svelte-check --tsconfig ./tsconfig.json` | `0 errors and 1 warning` (warning legado `{@const}` em `MemberManager.svelte`) | PASS |
| 9 | `prettier --check .` + `eslint` nos arquivos alterados | prettier PASS; eslint rc 0 (suíte completa não terminou no timeout local por carga da máquina; CI executa `bun run lint`) | PASS parcial `[EV]` |
| 10 | `npm run build` | adapter-node `✔ done` | PASS |
| 11 | `npx playwright test tests/e2e/factory-read-permission.e2e.ts --reporter=list` com API real `:3000` e preview real `:4173`, DB seedado e storageState mintado; `/api/v1/roles/me` e `/api/factory-jobs` interceptados com fixtures no browser | `3 passed` (setup + 2 testes; 24.8s); capturas 1400×900 `01-factory-read-sidebar.png` (papel `factory:read` vê Fábrica e tabela) e `02-org-admin-hidden.png` (`org:admin` isolado não vê link e recebe 403) | PASS |
| 12 | Scripts CI: path policy, canaries + self-test, gate integrity, deploy workflows + self-test; `cargo deny check bans licenses sources` | todos rc 0 / PASS; gate `all 15 db contract floors intact (172 total)` | PASS |
| 13 | CI remoto no head exato + ACR independente advisory | `[NV]` na escrita; recheck ao vivo de `ci-gate`/`rust-gate` verdes no head e ACR advisory antes do merge | NV |

**Limites e observações:**
- O `db-tests` remoto exercita a ordem de migrations em DB limpo; o backfill de Admin existente foi comprovado localmente no DB seedado (`UPDATE 1` → `UPDATE 0`).
- PostgreSQL local observado é 18.3; pesquisa de segurança recomenda produção ≥18.7 (follow-up operacional Tier 4, já fora do escopo deste PR).
- Papéis customizados que tenham apenas `org:admin` perdem acesso à fábrica (mudança intencional de least privilege); Admin builtin recebe `factory:read` pela migration/seed e continua coberto também se tiver wildcard `*`.
- A cópia exibida em 403 foi ajustada para `Você não tem permissão para ver os jobs da fábrica.` (não fala mais só em administradores).
- O hub real `factory-jobs/1` continua `[NV]`.
