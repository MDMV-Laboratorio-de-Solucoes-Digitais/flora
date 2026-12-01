# Intake — 134: files na transação tenant (RLS Fase 0g)

- **Slug**: `134-rls-files`
- **Created**: 2026-12-01
- **Source**: ciclo 80/20 autônomo; `STATE.md` (RLS 127–133); ADR-0005/0006; lacuna de rotas tenant-scoped restantes.
- **Tipo**: IMPLEMENTAÇÃO — hardening de tenancy com consumidor executável.

## Ideia como capturada

Os handlers de `/api/v1/files` ainda executam consultas de membership, workspace e arquivos no `db_pool` fora de uma transação tenant. O wrapper `TenantTx` e as guardas `*_in_tx` já existem e foram aplicados a tasks, notifications, channels, workspaces e search. Falta o slice de arquivos.

## Restated

Migrar todas as operações de banco do slice de arquivos para uma única transação tenant por request, derivada exclusivamente de `AuthExtractor::require_org()`. O upload multipart deve continuar fazendo streaming para o storage **fora** da transação longa; a persistência de metadados/quota ocorre em uma transação curta com GUC. Nenhum DTO, rota, status HTTP, limite, quota ou comportamento de download pode mudar.

## Origin & Context

- O RLS está inerte em runtime (sem policies/FORCE); a migração é pré-condição para a Fase 4 do ADR-0006.
- `flora-api/src/routes/files.rs` tem seis handlers e usa `FileService`, que por sua vez usa `PgFileRepository` com pool próprio.
- O padrão já provado está em `flora-api/src/routes/{tasks,notifications,channels,workspace,search}.rs` e em `flora-core/src/rls.rs`.
- O contrato `contract::files::db_` tem oito funções e o piso `files=8`; a mudança não cria novas funções `db_`.

## Perguntas e decisões

1. **Q1 (resolvida)**: o upload deve manter a transação aberta durante o streaming? **Não.** O arquivo é estagiado no storage fora da transação; uma transação curta valida membership/workspace e persiste metadados/quota.
2. **Q2 (resolvida)**: a trait `FileRepository` pode ganhar métodos `*_in_tx`? **Sim.** Não há outra implementação de produção; os métodos são necessários para o `FileService` reutilizar o mesmo executor.
3. **Q3 (resolvida)**: a mudança altera policies, roles ou deploy? **Não.** RLS runtime continua fora do escopo e sob autorização SE.

## Fora de escopo

Policies/FORCE, roles PG, connection string, credenciais, migrations, S3/RustFS, purge assíncrono, frontend, required checks, deploy, tag.
