# Feature Specification: 207 — Axe on Login Error Variants (GOV)

**Feature Branch**: `feat/225-axe-login-error` · **Created**: 2026-12-12 · **Status**: In progress
**Decision**: `.specify/assessments/207-axe-login-error/decision.md` (`Veredito: go`)
**Type**: GOVERNANÇA · **Origin**: lacuna nomeada nos ciclos 220/223 sobre a superfície da spec 213

## Goal

Auditar com axe WCAG 2.2 AA as duas variantes de mensagem de erro do login via
`?error=` (sessão expirada e fallback SSO), com zero violações exigidas.

## Requirements

- **FR-001**: `/login?error=session_expired` (contexto sem sessão) exibe `error.sessionExpired` e audita sem findings.
- **FR-002**: `/login?error=<outro>` (fallback) exibe `error.ssoFailed` e audita sem findings.
- **FR-003**: Nenhum código de produto muda; casos existentes do arquivo intactos.
