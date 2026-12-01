# Shape — 134: files na transação tenant

## Options

### Option A — Service com métodos `*_in_tx` + staging fora da transação (recomendada)

Adicionar `find_by_id_in_tx`, `find_by_workspace_id_in_tx`, `create_with_quota_in_tx` e `soft_delete_in_tx` à trait/implementação de arquivos. O `FileService` ganha variantes `*_in_tx` que recebem `&mut PgConnection`; o upload é estagiado no storage antes da transação e persistido em uma transação curta. A rota usa `begin_tenant`, `ensure_user_in_org_in_tx`, `ensure_workspace_in_org_in_tx`, `finish_tenant_tx`.

**Trade-offs**: maior mudança em `FileService` (refactor de upload), mas mantém o comportamento e evita transação longa.

### Option B — Migrar apenas leitura/listagem/deleção

Deixar upload/metadata no `FileService` atual e migrar get/download/delete/list. Menor diff, mas o slice fica inconsistente e a Fase 0g não fecha.

### Option C — Abrir a transação antes do multipart e mantê-la durante o upload

Diff menor, mas mantém uma conexão do pool durante todo o streaming do cliente. Risco de exaustão e transação longa; rejeitada.

## Recommendation

**Option A.** É a única que fecha o slice inteiro preservando o comportamento de streaming e sem manter transação aberta durante I/O de rede/disco. O refactor do upload deve ser mecânico: separar stage (storage/sniff) de persist (DB/quota), mantendo logs, cleanup e erros.

## Out of Scope (for the recommended option)

Policies/FORCE, roles PG, connection string, S3/RustFS, purge assíncrono, frontend, required checks, deploy, tag, novas funções `db_`, mudanças de DTO/rota/status.

## Assumptions to Validate

- `PgFileRepository` é a única implementação de produção de `FileRepository`.
- O `pg_advisory_xact_lock` de quota funciona no executor da transação tenant sem commit intermediário.
- O storage local aceita o mesmo path e o cleanup de um arquivo estagiado é idempotente o suficiente para ser best-effort.
- Os testes de contrato existentes exercitam upload, metadata, get, download, delete e list.
