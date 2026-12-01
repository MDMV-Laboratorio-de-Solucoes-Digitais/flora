# Define — 134: files na transação tenant

## Problem Statement

O slice de arquivos ainda executa consultas de banco no `db_pool` fora do `TenantTx`. Isso mantém uma inconsistência de tenancy: tasks, notifications, channels, workspaces e search já usam o GUC `app.current_organization_id`, mas upload, metadata, get, download, delete e list de arquivos não. A lacuna impede que a Fase 4 do RLS cubra o módulo de arquivos com confiança.

## Affected Users & Stakeholders

- Membro autenticado que usa `/files` e `/api/v1/files/*`.
- Organização que depende de isolamento cross-org.
- SWE que decide a ativação de policies/FORCE (ADR-0006).
- Mantenedor que precisa de evidência determinística antes do canário.

## Goals

- Executar membership, workspace guard e operações de arquivo no mesmo `TenantTx`.
- Preservar rotas, DTOs, status, limites, quota, storage local e comportamento de download.
- Evitar transação longa durante upload: staging de bytes fora da transação, persistência em transação curta.
- Provar GUC, reassert e ausência de vazamento em PostgreSQL 18 descartável.
- Manter o piso `files=8` e o gate 11 legs / 92.

## Non-Goals

- Ativar policies, FORCE, roles PG ou connection string em runtime.
- Trocar storage local por S3/RustFS.
- Alterar frontend, required checks, deploy, tag ou credenciais.
- Refatorar quota/purge além do necessário para o mesmo executor.
- Migrar `rbac`, `org`, `hitl` ou `select-organization` neste ciclo.

## Success Metrics

- `cargo test -p flora-tests 'contract::files::db_' -- --ignored --test-threads=1` → 8 passed.
- `cargo test --workspace` → 148 passed / 0 failed / 92 ignored (baseline; ajustar se novos testes).
- `check_gate_integrity.py` → PASS, 11 legs / 92.
- Prova descartável: GUC ativo, ausente, cross-org, mutação e pós-commit sem vazamento.
- Diff restrito aos paths do ciclo; frontend/migrations/workflows intocados.

## Cost of Inaction

O RLS fica permanentemente incompleto no módulo de arquivos; a Fase 4 não pode ser autorizada com confiança e o slice continua dependente apenas de filtros de aplicação. A dívida cresce a cada novo handler.

## Open Questions

Nenhuma bloqueante. A decisão de ativar policies em runtime continua sendo do SWE (Tier 4), fora deste ciclo.
