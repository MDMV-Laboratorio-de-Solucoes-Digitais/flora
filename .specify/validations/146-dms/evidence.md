# Evidence - 146: DMs 1:1 por organização (fatia REST)

- **Data**: 2026-12-02 · **Ambiente**: worktree `146-dms` sobre `github/dev` (`947437ab8a` + reconciliação #513), Postgres 18 em `127.0.0.1:15442`, API `127.0.0.1:3000`, preview `127.0.0.1:4173`.
- **Capturas**: `.specify/validations/146-dms/captures/alice-dm.png`, `bob-dm.png`.

| Passo | Ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `cargo fmt --all -- --check` | exit 0 | PASS |
| 2 | `cargo clippy -p flora-core -p flora-api -p flora-tests --all-targets -- -D warnings` | exit 0 (avisos de manifesto pré-existentes) | PASS |
| 3 | `cargo test -p flora-tests 'contract::dms::db_' -- --ignored --test-threads=1` (DB descartável recriada após a mudança de schema) | `6 passed; 0 failed` (idempotência, escopo por participante, envio+lista, self/não-membro 422, não-participante 403, conteúdo >10k 422) | PASS |
| 4 | `python3 scripts/ci/check_gate_integrity.py` | `all 12 db contract floors intact (107 total)` | PASS |
| 5 | `bun run check` | `4920 FILES 0 ERRORS 0 WARNINGS` | PASS |
| 6 | `bunx eslint` (dms.ts, página, i18n, e2e) | sem achados | PASS |
| 7 | `bun run test:unit -- --run --project server` | `117 passed` | PASS |
| 8 | `bun run build` | `✔ done` | PASS |
| 9 | Sonda Playwright: Alice abre DM com Bob e envia | mensagem visível; axe `/dms` sem achados | PASS |
| 10 | Sonda: Bob vê a conversa, lê e responde | mensagem e resposta visíveis; axe sem achados | PASS |
| 11 | Sonda: Alice recarrega e lê a resposta; preview atualiza | conteúdo presente e preview refletindo a última mensagem | PASS |
| 12 | `cargo clippy ... -D warnings` (após correções) | exit 0 | PASS |
| 13 | Reexecução da sonda após correções | 9/9 novamente | PASS |

Sonda: **9/9 checks passed** (`PROBE_RC=0`), com dois usuários reais (Alice/Bob) e sessões mintadas; reexecutada após a rodada de correções do ACR (in-tx, limite de 10k, ordenação por atividade, corrida do envio).

## Limitações

- Fatia REST sem realtime/anexos/não lidos; a lista ordena por `updated_at` da conversa (não bumpada por mensagem) - advisory para o próximo ciclo.
- CI/PR/promoção remotos: `[NV]` até observação ao vivo no PR.
