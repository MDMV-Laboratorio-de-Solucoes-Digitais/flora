# Feature Specification: 195 — Session-Expired 401 Mapping in Password Form (bugfix)

**Feature Branch**: `fix/213-session-expired-ux` · **Created**: 2026-12-11 · **Status**: In progress
**Decision**: `.specify/assessments/195-session-expired-mapping/decision.md` (`Veredito: go`)
**Constitution**: Flora · **Origin**: advisory recorrente das ACRs #798/#801/#804

## Goal

Um 401 de sessão (extractor) no `PasswordChangeForm` encerra a sessão local e volta
ao login com mensagem de expiração, em vez de acusar a senha atual.

## Requirements

- **FR-001**: No submit do form, resposta 401 com `error === 'invalid_credentials'` no corpo JSON segue exibindo `error.changePasswordCurrentWrong` (preservado); qualquer outro 401 (texto puro do extractor, `unauthorized`, `session_expired`) é tratado como sessão inválida.
- **FR-002**: Sessão inválida ⇒ `authState.logout()` local + navegação para `/login?error=session_expired`.
- **FR-003**: A página de login exibe `error.sessionExpired` ("Sua sessão expirou. Entre novamente.") quando `?error=session_expired`; demais códigos mantêm `error.ssoFailed`.
- **FR-004**: Validações de cliente, 422 e demais erros inalterados; backend intocado.
- **FR-005**: Testes client novos cobrem o ramo de sessão nas duas superfícies (forçada/settings) e a mensagem no login; suíte de regressão da credencial errada permanece verde sem alteração.
