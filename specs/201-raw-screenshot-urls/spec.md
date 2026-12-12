# Feature Specification: 201 — Raw URLs Mandatory for Screenshot Embeds

**Feature Branch**: `docs/219-raw-screenshot-urls` · **Created**: 2026-12-12 · **Status**: In progress
**Decision**: `.specify/assessments/201-raw-screenshot-urls/decision.md` (`Veredito: go`)
**Constitution**: Flora · **Origin**: incidente 404 nos embeds do #819 (URLs blob servem HTML)

## Goal

A convenção de screenshots do `AGENTS.md` prescreve a forma de URL que comprovadamente
renderiza como imagem no GitHub (`raw.githubusercontent.com`), e não `blob/<branch>/…`.

## Requirements

- **FR-001**: Bullet de screenshots no `AGENTS.md` (Frontend) prescreve URLs absolutas raw e proíbe explicitamente o formato blob, com a razão (serve HTML → imagem quebrada).
- **FR-002**: Nenhuma outra mudança de produto/código; embeds vivos já corrigidos nos PRs afetados (#819, #820, comentários #795/#804/#807/#817).
