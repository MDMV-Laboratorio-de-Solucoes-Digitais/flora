# Feature Specification: 202 — Axe Coverage for Public Login and Dark-Mode Password Routes

**Feature Branch**: `feat/220-login-dark-axe` · **Created**: 2026-12-12 · **Status**: In progress
**Decision**: `.specify/assessments/202-login-dark-axe/decision.md` (`Veredito: go`)
**Constitution**: Flora · **Origin**: `[NV]`s herdados dos ciclos 214/218

## Goal

O gate de axe WCAG 2.2 AA passa a cobrir também a página pública de login e as
variantes em dark mode de `/change-password` e da seção Senha em `/settings`.

## Requirements

- **FR-001**: Caso novo audita `/login` em contexto de browser sem storageState (sessão pública real), com prova de renderização do form.
- **FR-002**: Casos dark reusam `enableDarkMode` do seed-flow (emulateMedia + tema persistido + classe no `<html>` + settle) antes de auditar forçada (página inteira) e seção Senha (include existente).
- **FR-003**: Os 5 casos do arquivo usam o mesmo helper de auditoria (tags canônicas, summarize, anotação `wcag-axe`, expect vazio) e os arranjos de storage existentes não mudam de semântica.
- **FR-004**: Nenhum outro arquivo muda; violação real encontrada (se houver) é corregida minimamente no mesmo PR com evidência, nunca suprimindo a asserção.
