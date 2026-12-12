# Feature Specification: 194 — Voluntary Password Change in Settings

**Feature Branch**: `feat/212-settings-password` · **Created**: 2026-12-11 · **Status**: In progress
**Decision**: `.specify/assessments/194-voluntary-password-settings/decision.md` (`Veredito: go`)
**Constitution**: Flora · **Origin**: follow-ups das specs 191/192; dependência destravada pelas specs 192 (UI forçada) e 193 (revogação)

## Goal

Usuário autenticado por senha local (ou bootstrap) troca a própria senha em
`/settings`, reusando o formulário da troca forçada, sem sair da página ao concluir.

## Requirements

- **FR-001**: O form de troca de senha é extraído para `$lib/components/auth/PasswordChangeForm.svelte` com callback `onsuccess`; página `(auth)/change-password` preserva comportamento, textos e navegação (suíte da spec 192 verde sem alteração de asserções de placeholder).
- **FR-002**: `AuthState` persiste `authMethod` (`'password' | 'oidc' | null`); login por senha e bootstrap gravam `'password'`, callback OIDC grava `'oidc'`; payloads legados leem `null`; logout zera.
- **FR-003**: Settings renderiza a seção de senha somente quando `authMethod === 'password'`; OIDC e `null` não veem a seção.
- **FR-004**: A seção segue o padrão visual das demais (section com `aria-labelledby`, título/descrição pt-BR avisando que as demais sessões serão encerradas) e confirma o sucesso com `role="status"` sem navegar.
- **FR-005**: Submissão usa o endpoint existente (`POST /auth/change-password`, fetch direto com Bearer) com as mesmas validações de cliente da spec 192; em sucesso os campos são limpos.
- **FR-006**: Testes client cobrem presença/ausência da seção por método, mismatch sem rede, sucesso com confirmação na página e persistência do método; captura real headless do fluxo registrada em validations.
