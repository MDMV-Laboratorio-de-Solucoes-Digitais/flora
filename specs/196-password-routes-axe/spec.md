# Feature Specification: 196 — Axe Coverage for Password Routes

**Feature Branch**: `feat/214-password-axe` · **Created**: 2026-12-11 · **Status**: In progress
**Decision**: `.specify/assessments/196-password-routes-axe/decision.md` (`Veredito: go`)
**Constitution**: Flora · **Origin**: `[NV]` de a11y herdado dos ciclos 210/212/213

## Goal

As superfícies de senha (`/change-password` forçada e seção "Senha" em `/settings`)
entram no gate de axe WCAG 2.2 AA do e2e, com zero violações, seguindo o padrão do
seed-flow.

## Requirements

- **FR-001**: Spec e2e novo (`password-routes-a11y.e2e.ts`) roda no projeto chromium existente, com o storageState mintado pelo setup, sem fixtures backend novas.
- **FR-002**: Caso forçado: com `hasPendingPasswordChange` fundido no auth persistido, `/change-password` renderiza o form e o axe (página inteira, tags WCAG 2.2 AA) encontra zero violações.
- **FR-003**: Caso settings: com `authMethod:'password'` fundido, a seção "Senha" está visível e o axe (escopado à section) encontra zero violações.
- **FR-004**: O helper de auditoria espelha o do seed-flow (settle de animações, `summarizeWcagAudit`, anotação `wcag-axe`, falha em qualquer achado).
- **FR-005**: Execução local do spec registrado como evidência; nenhuma mudança de produto salvo violação real encontrada (correção mínima ou achado explícito no PR).
