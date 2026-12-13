# Plan 221 — bootstrap FORCE-safe via SECURITY DEFINER

Base `github/dev` fresca no ato da branch. Assessment: `.specify/assessments/221-bootstrap-force-safety/` (`Verdict: go`, Option 2).

1. **Migration** `20261213000002_security_definer_bootstrap.sql`: as 3 funções (FR-001) no padrão exato de 20261213000001 (cabeçalho, REVOKEs, bloco DO guarded com os 3 nomes + GRANT INSERT nas 6 tabelas + UPDATE users).
2. **Handler** (`flora-api/src/routes/bootstrap.rs`): chamar a função de criação com os campos dos modelos (struct FromRow local; nulls quando created=false); apagar `insert_tenant`/`insert_session`; `installation_is_empty` via função de contagem. Imports órfãos removidos.
3. **Startup** (`flora-core/src/config/bootstrap.rs`): trocar o UPDATE de `apply_startup_password` pela chamada secdef incondicional.
4. **Probe+grants**: `main.rs` (3 nomes, `ready == 14`, mensagem/doc) e `scripts/db/bootstrap_tenant_roles.sql` (3 nomes no IN list + GRANT INSERT).
5. **Provas**: fmt/clippy/test workspace; leg DB bootstrap 13/13 em PG18 descartável; ensaio `flora_app` via psql (migrations em ordem + script autoritativo com `app_password`, papel assumido, sem GUC: count→create→create-recusado→count=1→replace); oráculo; PR com tríade.

Rollback: reverter migration (append-only: nova migration de remoção não é o caminho — revert do PR em dev antes do flip) + chamadas; em ambiente já flipado, o rollback é não-flipar o pool (procedimento do runbook), nunca apagar funções em uso.
