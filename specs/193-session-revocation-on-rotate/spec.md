# Feature Specification: 193 — Session Revocation on Password Rotation

**Feature Branch**: `feat/211-session-revocation` · **Created**: 2026-12-11 · **Status**: In progress
**Decision**: `.specify/assessments/193-session-revocation-on-rotate/decision.md` (`Veredito: go`)
**Constitution**: Flora · **Origin**: limitação v1 da spec 191 + advisory da ACR do PR #795

## Goal

Ao rotacionar a senha em `POST /auth/change-password`, todas as sessões do usuário
exceto a que executou a troca são revogadas, e a gravação do novo hash é um
compare-and-swap sobre o hash verificado (sem janela verify→replace).

## Requirements

- **FR-001**: `SessionRepository::revoke_all_for_user_except_jti(user_id, except_jti)` inativa (`is_active=false`) toda sessão ativa do usuário com `jti` diferente e devolve a contagem.
- **FR-002**: Handler prova a senha atual (inalterado), revoga as demais sessões propagando erro (falha aborta antes de rotacionar), e só então grava o novo hash.
- **FR-003**: `replace_password_hash` exige `password_hash = expected_current_hash` no UPDATE; mismatch ⇒ nenhuma linha (handler responde 401 como hoje).
- **FR-004**: Sessão atual permanece válida; resposta HTTP inalterada (`{must_change_password:false}`).
- **FR-005**: Contrato DB `db_password_change_revokes_other_sessions` no leg `auth`: sessão alheia recebe 401 no refresh pós-troca, sessão atual refresha 200, exatamente 1 sessão ativa ao fim; asserts CAS no repositório. Piso auth 30→31 lockstep.
