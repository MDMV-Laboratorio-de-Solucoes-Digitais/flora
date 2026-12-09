# Problem Definition: Restaurar canal excluído pela interface

- **Slug**: 189-channel-restore-ui
- **Created**: 2026-12-09
- **Inputs used**: intake.md | research.md | user input (orquestração v5.1)

## Problem Statement

Quem apaga um canal na interface perde o caminho de volta: o soft-delete do ciclo 187 preserva canal e mensagens e expõe restore via API, mas nada na tela lista os excluídos do workspace nem oferece restaurá-los — o arrependimento depende de suporte manual, apesar de a recuperação ser um clique de distância no backend.

## Affected Users & Stakeholders

- **Users**: admins e membros com `channel:write` que apagam canal por engano ou querem desfazer um delete — [source: research.md]
- **Stakeholders**: mantenedores (contrato/piso messaging 187 a estender em lockstep)

## Goals

- Lista de canais excluídos do workspace visível apenas a quem pode restaurar, com data da exclusão.
- Restaurar em um clique a partir dessa lista, com o canal voltando à lista normal e as mensagens legíveis.
- Nenhuma exposição nova: viewer sem `channel:write` não vê nem lista excluídos (403 no servidor, seção oculta na UI).

## Non-Goals

- Purga física de soft-deleted (política de retenção é decisão separada — DEFER).
- Restore em massa, desfazer com Ctrl+Z/toast temporário, lixeira global cross-workspace.
- Mudança nas permissões do restore (187) ou no comportamento do DELETE.

## Success Metrics

- Fluxo UI: apagar canal → seção de excluídos o mostra com a data → Restaurar → canal de volta na lista com mensagens (E2E).
- Contrato DB: listagem de excluídos gated (403 viewer/não-membro; 200 com `channel:write`), isolamento workspace/org, restore existente inalterado; piso messaging sobe só com teste novo, em lockstep oracle+workflow.
- Regressão zero: suíte messaging 187 e E2E de canais seguem verdes; axe sem achados na seção.

## Cost of Inaction

O follow-up nomeado do 187 segue aberto: soft-delete sem recuperação visível é, para a pessoa usuária, equivalente a delete permanente — o valor de segurança do soft-delete se perde na última milha.

## Open Questions

- `[NV]` E2E com a seção em viewport real (distância/rolagem) — validar no roadmap.
