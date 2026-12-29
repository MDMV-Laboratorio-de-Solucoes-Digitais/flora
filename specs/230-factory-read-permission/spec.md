# Feature Specification: Permissão granular `factory:read`

**Feature Branch**: `feature/230-factory-read-permission`
**Created**: 2026-12-28
**Status**: Implemented
**Upstream**: follow-up da condição NC-3 de `specs/229-factory-jobs-screen` (assessment `.specify/assessments/flora-factory-jobs-monitor/decision.md`, `Veredito: go` conditional).

## User Scenarios

1. Um papel dedicado de operador/SWE recebe `factory:read` sem receber `org:admin` e acessa `/factory` e `/api/factory-jobs`.
2. Um Admin existente continua acessando após upgrade: a migração faz backfill de `factory:read` nos papéis builtin `Admin` criados antes da permissão.
3. Um papel com apenas `org:admin` (sem `factory:read` nem `*`) não recebe acesso à fábrica; negação continua server-side, fail-closed.
4. Administração de papéis aceita criar/editar papéis com `factory:read` canônico (e tolera o alias legado `FactoryRead` no frontend).

## Functional Requirements

- **FR-001**: `Permission` em `flora-core/models/role.rs` MUST incluir `FactoryRead` com display/FromStr `factory:read`, alias legado `FactoryRead` e presença em `Permission::ALL`.
- **FR-002**: migração SQL aditiva/idempotente MUST adicionar `factory:read` aos papéis builtin `Admin` existentes que ainda não o têm.
- **FR-003**: `dev-seed.sql` MUST incluir `factory:read` no papel builtin `Admin`.
- **FR-004**: o proxy `/api/factory-jobs` MUST exigir `factory:read` ou `*`; `org:admin` isolado MUST ser negado (403); a mensagem 403 em pt-BR MUST refletir permissão, não apenas administrador.
- **FR-005**: a sidebar MUST exibir a entrada Fábrica apenas para quem tem `factory:read` (ou `*`); o editor de papéis MUST oferecer `factory:read`; a autorização continua server-side.
- **FR-006**: testes determinísticos cobrem enum/FromStr, backfill via migração/seed, cliente de permissões, rota e negação; sem rede/segredo.

## Success Criteria

- Usuário com `factory:read` acessa `/factory`; usuário só com `org:admin` recebe 403 no proxy e não vê o link.
- Admin existente não perde acesso após a migração; papéis customizados podem receber a permissão sem admin total.
- Gates Rust/frontend/CI verdes no PR; rollback documentado.
