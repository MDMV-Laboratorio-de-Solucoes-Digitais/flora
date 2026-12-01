# Roteiro de testes — ciclo 134: files na transação tenant (RLS Fase 0g)

**Slug**: `134-rls-files` · **Data**: 2026-12-01 · **Base**: `feffadb9c3` · **Branch**: `feature/134-rls-files` · **Worktree**: `.specify/queue/worktrees/rls-files-20261201`

## Escopo / consumidor

Migrar o slice de arquivos para a transação tenant, reutilizando `TenantTx` (127) e as guardas `*_in_tx` (128). Consumidor: membro autenticado que usa `POST /api/v1/files`, `POST /api/v1/files/upload`, `GET /api/v1/files`, `GET /api/v1/files/{id}`, `GET /api/v1/files/download/{id}` e `DELETE /api/v1/files/{id}`.

**Superfície**: backend HTTP + PostgreSQL 18; não há UI nova. O download continua servindo bytes do storage local. Fora de escopo: policies/FORCE em runtime, S3/RustFS, frontend, required checks, deploy, tag.

## Pré-condições

- Worktree isolada e branch `feature/134-rls-files`; base `feffadb9c3`.
- PostgreSQL 18 descartável com migrations de `flora-core/src/migrations/sql/`; `FLORA_DATABASE__POSTGRES_URL` e `DATABASE_URL` iguais.
- Nenhum segredo real; storage em `/tmp` descartável.
- Gate do ALVO: 11 legs / 92 pisos, `files=8`.

## Passos

1. **Estrutura** — inspecionar `flora-api/src/routes/files.rs`: cada handler deve ter `begin_tenant`/`finish_tenant_tx`; upload deve ter `stage_upload` + `persist_staged_upload_in_tx`; nenhuma consulta de arquivo via `state.file_service.get_file/list_files/create_file/delete_file` no handler. **Esperado**: 6 handlers migrados; 0 `ensure_workspace_in_org`/`PgMembershipRepository` no route. **Automatizável**: sim.
2. **Formatação/lints** — `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo deny check bans licenses sources`. **Esperado**: RC 0; sem `#[allow]`, sem dependência nova. **Automatizável**: sim.
3. **Testes de workspace** — `cargo test --workspace`. **Esperado**: 148 passed / 0 failed / 92 ignored. **Automatizável**: sim.
4. **Contratos de arquivos** — `cargo test -p flora-tests 'contract::files::db_' -- --ignored --test-threads=1` em PG18 descartável. **Esperado**: 8 passed / 0 failed; upload, download, get, delete, list, quota e guards preservados. **Automatizável**: sim.
5. **Gate** — `python3 scripts/ci/check_gate_integrity.py`. **Esperado**: PASS, 11 legs / 92, piso `files=8`. **Automatizável**: sim.
6. **Prova RLS descartável** — em DB com policy restritiva em `files`: (i) GUC A → só A; (ii) sem GUC → 0; (iii) GUC B → A invisível; (iv) policy `USING(true)` → cross-org visível (não vacuidade); (v) restaurar → 0; (vi) GUC não vaza após commit. **Esperado**: 1/1, 0, 1/0, 1, 0, EMPTY. **Automatizável**: sim (psql).
7. **Higiene de diff** — `git diff --check`; `git status --short`; confirmar apenas paths do ciclo. **Esperado**: RC 0; sem frontend/migration/workflow. **Automatizável**: sim.
8. **Frontend** — não aplicável (backend-only); registrar `N/A` no evidence.

## Capturas

As saídas observadas são registradas em `.specify/validations/134-rls-files/evidence.md` com comando, saída e timestamp. Nenhum resultado é inventado; `[NV]` é usado para o que não foi observado.
