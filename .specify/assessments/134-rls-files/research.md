# Research — 134: files na transação tenant

## Users & Demand

- **Membro autenticado**: envia, lista, baixa e apaga arquivos da própria organização/workspace.
- **Admin da organização**: depende de isolamento consistente entre organizações.
- **Mantenedor/SWE**: precisa da Fase 0 do RLS completa antes de autorizar policies/FORCE em runtime.

Demanda observável: os contratos de arquivos já cobrem happy path, cross-org, quota, listagem e workspace inválido; o handler ainda usa o pool fora do GUC.

## Prior Art

- `flora-core/src/rls.rs` (`begin_tenant`, `TenantTx`, `reassert`, `commit`).
- `flora-api/src/routes/notifications.rs` e `workspace.rs`: padrão `finish_tenant_tx`, guardas `*_in_tx`.
- `flora-core/src/repositories/{notification,workspace,role}_repository.rs`: métodos inerentes `*_in_tx` com SQL/bindings idênticos.
- `flora-tests/src/contract/{tasks,notifications,workspace,search}.rs`: provas de GUC ativo/ausente/cross-org e não vazamento.

## Market & Context

Não há dependência externa nova. O valor é interno e de segurança: reduzir a superfície de queries fora do contrato tenant e permitir que o canário RLS cubra o módulo de arquivos. A alternativa de manter o upload sob o pool deixa o slice inconsistente e impede a Fase 4.

## Data & Constraints

- `FileService` concentra validação, storage local, SHA-256, quota e logging; o `PgFileRepository` usa `create_with_quota` com advisory locks.
- O storage não é transacional; bytes órfãos são evitados por cleanup best-effort em erro.
- O `TenantTx` deve ser a primeira operação de banco da transação; `set_config(..., true)` não pode ser substituído por `SET` ou escopo de sessão.
- Limite de upload/cota e DTOs são contrato público e não podem mudar.
- O upload pode ser lento; segurar uma conexão do pool durante o streaming é risco operacional.

## Evidence Against the Idea

- A mudança toca storage + DB; um erro de cleanup pode deixar bytes órfãos.
- Adicionar métodos à trait aumenta a superfície de manutenção.
- A prova de RLS em runtime continua dependendo de policies, que não serão ativadas neste ciclo.

Mitigação: estagiar fora da transação, cleanup em erro, methods com SQL idêntico, testes de contrato existentes e prova descartável de GUC.

## Gaps & Open Questions

- Upload multipart staging é o ponto mais delicado; a implementação deve garantir que bytes só sejam persistidos após validação tenant.
- Não há policy ativa; a prova é em DB descartável.
- Rotas restantes (`rbac`, `org`, `hitl`, `select-organization`) permanecem para ciclos seguintes.

## Sources

- `docs/adr/0005-rls-multi-tenant-fail-closed.md`
- `docs/adr/0006-rollout-rls-sem-required-check-condicional.md`
- `flora-core/src/rls.rs`
- `flora-api/src/routes/{notifications,workspace,channels,tasks,search}.rs`
- `flora-core/src/repositories/file_repository.rs`
- `flora-core/src/services/file_service.rs`
- `flora-tests/src/contract/files.rs`
- `specs/127-rls-tenant-tx` … `specs/133-rls-search`
