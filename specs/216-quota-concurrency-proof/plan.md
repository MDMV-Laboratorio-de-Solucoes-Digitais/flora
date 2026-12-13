# Plan 216 — concurrent quota proof

Base `github/dev@561cebcadc`. Assessment: `.specify/assessments/216-quota-concurrency-proof/` (decision `go`, rota curta).

1. **Contrato** (`flora-tests/src/contract/files.rs`): ao lado de `db_aggregate_quota_rejects_second_upload`, adicionar `db_quota_concurrent_uploads_serialize` reusando `db_state_with_config` (quotas 10/10), `seed_user_org_workspace`, `multipart_body` e `count_files_in_dir`. Por rodada (×3): quatro uploads de 6 bytes ("aaaaaa"…"dddddd", nomes distintos) via `tokio::spawn` sobre clones do router; coleta status de todos; afirma 1×201 + 3×413 `file_too_large`, `find_by_workspace_id` com exactly 1 item, 1 blob no diretório do workspace, 0 em `.tmp`.
2. **Floors**: `run_leg files … 9→10` no `rust.yml`; `"files": 10` no `FLOORS` do oráculo (total 169).
3. **Evidência**: PG 18 descartável; leg `files` completo (`--ignored --test-threads=1`) + oráculo; repetir o contrato novo isoladamente 1× adicional como sanity de não-flakiness (3 rodadas internas já cobrem).
4. **Docs**: linhas de correção append-only em `OBJETIVO.md` e `ROADMAP.md` (quota concorrente provada; demais resíduos abertos).
5. **PR**: tríade (CI verde no head, evidência, ACR).
