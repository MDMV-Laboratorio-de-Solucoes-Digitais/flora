# Feature Specification: 203 — Revoked Sessions Notice on Password Change

**Feature Branch**: `feat/221-revoked-notice-ui` · **Created**: 2026-12-12 · **Status**: In progress
**Decision**: `.specify/assessments/203-revoked-sessions-notice/decision.md` (`Veredito: go`)
**Constitution**: Flora · **Origin**: follow-up da spec 197 (campo `revoked_sessions` sem consumidor de UI)

## Goal

Ao trocar a senha em settings encerrando outras sessões, o usuário vê quantas
sessões foram encerradas, na própria página.

## Requirements

- **FR-001**: `PasswordChangeForm` repassa a contagem ao `onsuccess(revokedSessions)` lida do JSON 200 (numérica >0; ausente/ilegível ⇒ 0).
- **FR-002**: Settings exibe `settings.passwordChangedWithRevoked` formatado quando a contagem é >0; caso contrário mantém `settings.passwordChanged` (preserved).
- **FR-003**: Página forçada inalterada (handler ignora o argumento; navegação e limpeza de flag idênticas).
- **FR-004**: Testes client cobrem contagem presente (mensagem com N) e ausente (mensagem atual); e2e real com duas sessões prova o aviso com 1 e gera o screenshot depois.
