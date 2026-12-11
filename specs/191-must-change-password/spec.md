# Feature Specification: 191 — Must Change Password (provisioned users)

**Feature Branch**: `feat/209-must-change-password` · **Created**: 2026-12-11 · **Status**: In progress
**Decision**: `.specify/assessments/191-must-change-password/decision.md` (`Veredito: go`)
**Constitution**: Flora v1.4.0 · **Origin**: DEFER-1 do INBOX lights-out (qualificação 137)

## Goal

Usuário local provisionado por um admin nasce com `must_change_password=true`; o login
por senha sinaliza o flag e `POST /auth/change-password` permite rotacionar a credencial
inicial (limpando o flag) após provar a senha atual.

## Requirements

- **FR-001**: Migration forward-only adiciona `users.must_change_password BOOLEAN NOT NULL DEFAULT false`.
- **FR-002**: Usuário criado pelo provisionamento de membros (`provision_new_member_user_in_tx`) nasce com o flag `true`; demais caminhos (OIDC, bootstrap, criação direta) nascem `false`.
- **FR-003**: `POST /auth/password/login` inclui `must_change_password` (bool) no payload de sessão.
- **FR-004**: `POST /auth/change-password` exige sessão verificada (`AuthExtractor`); body `{current_password, new_password}`.
- **FR-005**: Credencial atual errada (ou usuário sem senha local) → 401 sem oracle de existência; nova senha fora da policy (15..1024/complexidade) → 422 `Validation`.
- **FR-006**: Troca válida grava o novo hash Argon2id, atualiza `password_updated_at` e limpa o flag atomicamente; resposta `{must_change_password:false}`.
- **FR-007**: Contrato DB no leg `auth` cobre o ciclo completo + piso 29→30 lockstep.
