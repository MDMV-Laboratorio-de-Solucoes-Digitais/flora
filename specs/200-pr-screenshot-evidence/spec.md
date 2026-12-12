# Feature Specification: 200 — Mandatory Before/After Screenshots in UI PRs

**Feature Branch**: `docs/218-pr-screenshots` · **Created**: 2026-12-11 · **Status**: In progress
**Decision**: `.specify/assessments/200-pr-screenshot-evidence/decision.md` (`Veredito: go`)
**Constitution**: Flora · **Origin**: instrução direta do operador (screenshots antes/depois obrigatórios em PRs de UI/UX/design)

## Goal

Toda mudança de UI/UX/design passa a carregar screenshots antes/depois versionados e
embutidos no PR; os ciclos 210/212/213/217 ganham os pares retroativamente.

## Requirements

- **FR-001**: Pares antes/depois versionados em `.specify/validations/{210,212,213,217}-*/captures/` (login, settings, header de tarefas), conferidos visualmente.
- **FR-002**: O PR deste ciclo embute os pares com links relativos aos arquivos do branch.
- **FR-003**: Comentários pós-merge nos PRs #795/#804/#807/#817 apontando para os PNGs em `dev`.
- **FR-004**: Convenção registrada no `AGENTS.md` (seção Frontend): PR que altera UI/UX/design exige screenshots antes/depois embutidos, sem exceção por ciclo.
- **FR-005**: Nenhum código de produto alterado; capturas são do app real (builds da worktree atual e pré-217 onde o "antes" exige).
