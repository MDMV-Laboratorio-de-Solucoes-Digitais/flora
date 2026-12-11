# Feature Specification: 197 — Auth Audit Events and Revoked Count

**Feature Branch**: `feat/215-auth-audit` · **Created**: 2026-12-11 · **Status**: In progress
**Decision**: `.specify/assessments/197-auth-audit-events/decision.md` (`Veredito: go`)
**Constitution**: Flora · **Origin**: advisory da ACR #801 + gap de observabilidade do ROADMAP (P1)

## Goal

Eventos de segurança de autenticação (login, falha com motivo interno, troca de
senha) emitem eventos estruturados de auditoria, e a troca expõe quantas sessões
foram revogadas.

## Requirements

- **FR-001**: `password_login` registra `audit password_login_failed` (motivo interno `unknown_user`/`inactive_user`/`no_password_hash`/`wrong_password`/`wildcard_consumed`) mantendo o 401 uniforme byte-idêntico; sucesso registra `audit password_login_succeeded` com `user_id` e `must_change_password`.
- **FR-002**: `change_password` registra `audit password_change_completed` com `user_id`, `revoked_sessions` e `was_forced`.
- **FR-003**: A resposta 200 da troca inclui `revoked_sessions` (contagem real do repo); demais campos inalterados.
- **FR-004**: Nenhum evento carrega e-mail, senha ou hash; campos limitados a ids, contadores, booleanos e motivos estáticos.
- **FR-005**: O contrato existente da spec 193 assevera `revoked_sessions == 1` (piso do leg intacto em 31); frontend intocado (campo ignorado).
