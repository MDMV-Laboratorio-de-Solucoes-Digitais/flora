# Feature Specification: 192 — Forced Password Change UI (spec 191 follow-up)

**Feature Branch**: `feat/210-forced-password-ui` · **Created**: 2026-12-11 · **Status**: In progress
**Decision**: `.specify/assessments/192-forced-password-ui/decision.md` (`Veredito: go`)
**Constitution**: Flora · **Origin**: follow-up nomeado da spec 191 (PR #795, ciclo 209)

## Goal

Usuário local provisionado por admin que entra com a senha inicial é levado, no
navegador, a `/change-password` e só sai de lá (ou do guard do `(app)`) depois de
rotacionar a credencial via `POST /auth/change-password` (spec 191).

## Requirements

- **FR-001**: `AuthState` carrega `mustChangePassword` persistido (`flora.auth.v1`), default `false`; `login` aceita o flag e `clearMustChangePassword()` o limpa com persistência; `logout` zera.
- **FR-002**: Login por senha com `must_change_password:true` no payload navega para `/change-password` (antes do `next_step`); sem o flag, comportamento atual intacto.
- **FR-003**: Nova rota `(auth)/change-password` com formulário atual/nova/confirmação; guards: sem sessão → `/login`; sem flag → destino normal (org definida ? `/tasks` : `/select-org`).
- **FR-004**: Validações de cliente antes da rede: nova fora da policy (`isValidFloraPassword`), nova ≠ confirmação, nova == atual — mensagens pt-BR próprias, nenhuma chamada feita.
- **FR-005**: Submit usa fetch direto com Bearer (401 = senha atual errada, sem `lockSession`); erros mapeados em pt-BR (401 → atual incorreta; 422 → policy; demais → `backendErrorMessage` com fallback próprio).
- **FR-006**: Sucesso limpa o flag no estado/persistência e navega ao destino normal.
- **FR-007**: Guard do `(app)/+layout.svelte` redireciona para `/change-password` enquanto o flag estiver ligado (antes do redirect de org), inclusive por navegação direta/recarregamento.
- **FR-008**: Testes no projeto `client` (job required) cobrem login sinalizado, guards da página, validações, 401 e sucesso; captura real headless do fluxo contra API local registrada em validations.
