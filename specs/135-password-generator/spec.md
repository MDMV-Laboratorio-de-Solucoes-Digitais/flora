# Feature Specification: Gerador CSPRNG de Senhas Fortes e Provisionamento Local

**Feature Branch**: `feature/135-password-generator`
**Created**: 2026-12-01
**Status**: Approved (`Veredito: go`)
**Input**: Imposição GO do SWE qualificada em `.specify/assessments/135-password-generator/decision.md`.

## User Scenarios & Testing

### User Story 1 - Gerador de senha forte no First Seed Bootstrap (Priority: P1)
Como operador inicializando o Flora pela primeira vez, quero gerar, visualizar e copiar uma senha forte com um clique diretamente no formulário de Bootstrap para criar o administrador raiz sem erros de validação.

**Acceptance Scenarios**:
1. **Given** instância sem organizações (`canBootstrap = true`), **When** o operador clica em `Gerar senha forte`, **Then** o campo `#adminPassword` recebe uma senha `xxxxxx-xxxxxx-xxxxxx-xxxxxx` (27 chars) válida para `PasswordService`, é exibido em `type="text"`, e um anúncio `role="status"` informa a geração sem expor a senha no texto do status.
2. **Given** senha gerada no Bootstrap, **When** o operador clica em `Copiar senha`, **Then** a senha é copiada via Clipboard API (ou fallback `.select()`).

### User Story 2 - Provisionamento de novo usuário local com gerador em `/settings` (Priority: P1)
Como administrador de organização em `/settings`, quero marcar "Criar nova conta local com senha", preencher nome e e-mail, gerar uma senha forte válida, copiá-la e adicionar o membro numa única ação.

**Acceptance Scenarios**:
1. **Given** `POST /api/v1/roles/members` com `{ email, role_id, display_name, password }` para e-mail inexistente, **When** chamado por OrgAdmin/RoleWrite, **Then** cria `User` ativo com hash Argon2id e `Membership` na transação tenant (`201 Created`) e `POST /api/v1/auth/password/login` autentica o usuário com `200 OK`.
2. **Given** `POST /api/v1/roles/members` com `password` quando `email` já existe em `users`, **When** chamado, **Then** retorna `409 Conflict` (`DuplicateEntry`) sem alterar o `password_hash` do usuário existente (anti-takeover).
3. **Given** `POST /api/v1/roles/members` com `password` < 15 chars ou sem classe exigida, **When** chamado, **Then** retorna `422` (`field: "password"`) e reverte a transação.
4. **Given** `POST /api/v1/roles/members` sem `password`, **When** chamado, **Then** preserva o comportamento legado para usuário já existente.

## Functional Requirements
- **FR-001**: `generateFloraPassword` DEVE usar `crypto.getRandomValues` com *rejection sampling* em nível de byte (`byte < 248`) sobre alfabeto de 62 chars sem homóglifos (`0O1lI`) e sem `$`/aspas/barras, e *rejection sampling* de candidato inteiro garantindo todas as 4 classes, no formato `xxxxxx-xxxxxx-xxxxxx-xxxxxx`.
- **FR-002**: `validateFloraPassword` DEVE espelhar exatamente os critérios de `PasswordService::validate_password` (15..=1024 chars, maiúscula, minúscula, dígito, símbolo de `!@#$%^&*()_+-=[]{}|;:,.<>?`).
- **FR-003**: `PasswordGeneratorField.svelte` DEVE suportar `mode="self"` (`autocomplete="new-password"`) e `mode="admin-provision"` (`autocomplete="off"` + `data-1p-ignore`/`data-bwignore`/`data-lpignore`), botões Gerar, Copiar e Mostrar/Ocultar, e status `aria-live="polite"` sem vazar o segredo.
- **FR-004**: `AddMemberRequest` DEVE aceitar `display_name: Option<String>` e `password: Option<String>` com `#[serde(deny_unknown_fields)]` e `Debug` customizado redigindo `password`.
- **FR-005**: `add_member` com `password` DEVE executar em `TenantTx` (`begin_tenant` + `reassert` + `commit`/`rollback`) e rejeitar e-mail existente com `409 Conflict`.
- **FR-006**: `check_gate_integrity.py`, `rust.yml` e `AGENTS.md` DEVEM refletir `rbac: 6` e `93 total` em lockstep.

## Success Criteria
- **SC-001**: `contract::rbac::db::db_` `6 passed; 0 failed` em PG18 e `check_gate_integrity.py` `PASS (93 total)`.
- **SC-002**: `bun run test:unit -- --run --project server`, `check`, `lint`, `build` e `test:e2e` verdes, com `0` violações WCAG 2.2 AA e prova `password/login` 200 OK para o usuário criado.
