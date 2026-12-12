# Evidence — 203 workspace export (spec 190)

- Base: `github/dev@042f30e64`; branch `feat/203-workspace-export`; data: 2026-12-11.
- Venue: CLI local; PG18 descartável (DB `flora_203_check`).

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `cargo test -p flora-tests 'contract::workspace::db::db_' -- --ignored --test-threads=1` | **5 passed / 0 failed** — inclui `db_workspace_export_full_content_for_member` (task/nota/mensagem/arquivo/membro presentes, filename no disposition) e `db_workspace_export_denied_for_non_member_and_cross_org` (422 cross-org, 403 não-membro) | PASS |
| 2 | `cargo fmt --all -- --check`; clippy `--workspace --all-targets -D warnings` | PASS; PASS (exit 0, log em `/tmp/opencode/clippy203c.log` da sessão) | PASS |
| 3 | `python3 scripts/ci/check_gate_integrity.py` | PASS — `all 15 db contract floors intact (159 total)` (workspace 3→5 lockstep) | PASS |
| 4 | CI remoto + ACR no PR | [NV] até o PR; merge só com tríade | PENDING |

Notas de implementação: handler `export_workspace` segue o precedente `export_tasks` (membership + `ensure_workspace_in_org_in_tx` + uma `TenantTx`); coleta fragmentada em helpers (`collect_workspace_channels`, `collect_channel_messages`, `collect_workspace_files`) para o limite pedantic de linhas; loops keyset/offset provam completude sem truncamento silencioso dentro da semântica dos repos.

## Round 1 ACR (INCORRECT) → correções

- **B1 (HIGH):** loops por offset nunca terminavam com ≥100 linhas — os repos de mensagens/arquivos ignoram `offset` (só `LIMIT`, ordem DESC). Corrigido com `list_all_for_export_in_tx` em `PgMessageRepository`/`PgFileRepository` (precedente de tasks: completo, `ORDER BY created_at ASC, id ASC`, sem paginação); loops removidos do handler.
- **B2 (HIGH):** ordenação FR-004 violada em 5/6 seções. Corrigido: tasks já estava correta; mensagens/arquivos vêm ordenados das novas queries; notas/canais/membros ordenados deterministicamente no handler (`sort_by_key`).
- **Prova:** sementes estendidas para 105 mensagens e 101 arquivos no contrato de export; leg workspace verde (5/5) e clippy exit 0 reexecutados após as correções. Segurança/autorização foi confirmada OK pela ACR (sem bypass cross-org).
