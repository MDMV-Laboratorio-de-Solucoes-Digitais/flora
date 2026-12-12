# Evidence — 222 assignee_id no import de tarefas (spec 204)

- Base: `github/dev@ead96c25c`; branch `feat/222-import-assignee`; data: 2026-12-12.

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 0 | Abertura: `gh pr list` + `gh pr view 827` + `ls` INBOX recentes | 0 PRs abertos; #827 MERGED pelo SWE 2026-12-12T03:17:20Z (`f1bb7e3b7` — ciclo 221 em produção); delta de INBOX = hub-light runner (dark-factory) + rotação Cloudflare (SWE Tier 4): classificados dono alheio, adendo na triagem da Autonoma, senhum dotfile lido; preservadas intocadas | PASS |
| 1 | Leg `contract::tasks::db::db_` em PG18 fresco | **14 passed / 0 failed** (CSV: assignee válido persistido + UUID inválido pulado; JSON: assignee=self persistido + cross-org aborta sem criar; pré-existentes intactos) | PASS |
| 2 | `cargo test --workspace` | exit 0, 0 FAILED | PASS |
| 3 | fmt/clippy/oráculo | fmt PASS; clippy exit 0 (após `single_match`→if-let e extração de helper p/ ≤100 linhas no teste JSON); oráculo PASS — `all 15 db contract floors intact (162 total)` | PASS |
| 4 | `check_endpoints.py` prod (1ª sonda web_root 0 transitório pós-merge; retry) | `ok=true` 7/7 na nova tentativa [EV] | PASS |
| 5 | CI remoto + ACR no PR | [NV] até o PR | PENDING |

Incidentes de implementação registrados: (a) helper retornou `std::result::Result<_, String>` qualificado por colisão com o alias `flora_core::Result` (ciclos anteriores); (b) clippy `single_match` no parse do UUID do CSV → reestruturado em if-let; (c) teste JSON passou de 100 linhas com a fase cross-org → extraído `assert_cross_org_assignee_aborts_import`; (d) ACR round 1 do #828 (CORRECT) apontou advisory: a prova do `restore_formula` foi removida do contrato CSV ao reaproveitar a linha `'=SUM(A1)` como UUID inválido → linha restaurada como item próprio sem assignee, contadores CSV imported 3 / skipped 3, leg reexecutada **14 passed**; (e) corrida de artefatos no `CARGO_TARGET_DIR` compartilhado (sessão paralela com `flora-core` antigo) produziu erros espúrios `no field must_change_password` → reexecução em target dedicado confirmou 14 passed + clippy 0.
