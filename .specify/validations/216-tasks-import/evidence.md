# Evidence — 216 importação de tarefas em JSON (spec 198)

- Base: `github/dev@c98030e8f`; branch `feat/216-tasks-import`; data: 2026-12-11.

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 0 | Abertura: `gh pr list` + `gh pr view 812` + inventário git/ledger | 0 PRs abertos; #812 MERGED pelo SWE 2026-12-11T20:50:12Z (`6706a300b`, promoção combinada 214+215 — drenada fechada, sem ação); ledger 215 `done`+escalação suplementar; INBOX Autonoma sem delta; `impl/*` + `visual/154-157` preservadas intocadas | PASS |
| 0b | Pesquisa no código (`import_tasks` CSV) | premissa corrigida em campo: rota/semântica de import já existe para CSV — escopo virou variante JSON sobre o mesmo núcleo validado | PASS |
| 1 | Leg `contract::tasks::db::db_` em PG18 fresco | **14 passed / 0 failed** (novo `db_task_import_json_*`: 2 criadas com status, puladas nas posições 2 e 4, cross-org 422 sem criar; contrato CSV intacto) | PASS |
| 2 | `cargo test --workspace` | exit 0, 0 FAILED | PASS |
| 3 | fmt/clippy/oráculo | fmt PASS; clippy exit 0 após backticks em doc (`PascalCase`/`Todo`); oráculo PASS — `all 15 db contract floors intact (162 total)` | PASS |
| 4 | `check_endpoints.py` prod (1ª sonda web 0 transitório; retry) | `ok=true` 7/7 na nova tentativa [EV] | PASS |
| 5 | CI remoto + ACR no PR | [NV] até o PR | PENDING |

Incidentes registrados: (a) helper retornou `Result<T, String>` sem qualificar, colidindo com o alias `flora_core::Result<T>` do arquivo (E0107/E0308) → `std::result::Result`; (b) clippy `doc_markdown` pegou `PascalCase` sem backticks no doc do campo → corrigido. Nenhum outro entrave.
