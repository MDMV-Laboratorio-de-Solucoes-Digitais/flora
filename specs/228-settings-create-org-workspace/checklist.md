# Requirements-quality Checklist: 228 — Settings: criar organização e workspace com retorno real

**Purpose**: revisão de qualidade dos requisitos antes da implementação.
**Created**: 2026-12-16
**Feature**: [spec.md](./spec.md)

## Completude

- [x] CHK001 Cada história tem teste independente declarado (US1/US2).
- [x] CHK002 Todo FR cobre um comportamento observável (payload, mensagens, estados desabilitado/em andamento).
- [x] CHK003 Edge cases listados (slug vazio, sessão sem org, falha de rede).

## Consistência

- [x] CHK004 Slug definido uma única vez (FR-002) e reaproveitado pelo edge case.
- [x] CHK005 Nenhum requisito contradiz o contrato existente do endpoint (`{name, slug}` no backend).

## Mensurável

- [x] CHK006 SC-001..003 verificáveis por teste/deploy com critério explícito.
- [x] CHK007 Assumptions nomeadas (slug obrigatório no contrato; refresh cai para A) em vez de silêncio.

## Não-ambíguo

- [x] CHK008 "Retorno real" definido como sucesso visível ou erro traduzido (nenhum caminho silencioso).
- [x] CHK009 Sem termos novos não definidos (slug, mensagem traduzida, desabilitado).
