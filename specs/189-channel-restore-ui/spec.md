# Feature Specification: 189 — restaurar canal excluído pela interface

**Feature Branch**: `feature/189-channel-restore-ui`
**Created**: 2026-12-09
**Status**: Draft
**Input**: follow-up nomeado no ciclo 187 (restore UI); assessment 189 (`Verdict: go`, R1).

## User Scenarios & Testing

### US1 - Ver os excluídos do workspace (P1)

Como membro com `channel:write` (ou admin), abro Canais e vejo uma seção "Canais excluídos" com os canais soft-deleted do workspace selecionado, cada um com nome e data da exclusão. Como viewer, não vejo a seção.

### US2 - Restaurar em um clique (P1)

Como a mesma pessoa, clico Restaurar num excluído e o canal volta à lista normal com as mensagens intactas, sem reload manual.

**Acceptance Scenarios**:

1. Given canal apagado por admin, when membro com `channel:write` lista `GET /channels?workspace_id=…&deleted=true`, then 200 com o canal (e `deleted_at`) e sem canais vivos.
2. Given viewer (sem `channel:write`), when lista com `deleted=true`, then 403; sem o parâmetro, a listagem normal segue inalterada para todos os membros.
3. Given excluído de outro workspace ou outra org, when listo os excluídos deste workspace, then ele não aparece (isolamento por workspace/org da sessão).
4. Given seção na UI, when clico Restaurar, then POST restore existente (200) e o canal reaparece na lista ativa; erro de rede mantém o item na seção com mensagem no padrão da página.
5. Given canal vivo, when restaurado pela API (fluxo 187), then 404 inalterado.

## Requirements

- FR-001 (listagem gated de excluídos): `GET /channels` com `deleted=true` exige membership (já existente) + `CHANNEL_WRITE_PERMISSIONS` via `ensure_any_permission_in_tx` antes de ler; devolve soft-deleted do workspace da query ordenados por `deleted_at` desc; sem o parâmetro, comportamento atual intacto.
- FR-002 (DTO): `ChannelResponse` expõe `deleted_at` (null em canais vivos) sem remover campos existentes; `ApiChannel`/`toChannel` do frontend aceitam o campo.
- FR-003 (seção na sidebar): página de canais exibe "Canais excluídos" apenas quando a pessoa pode restaurar (mesmo conjunto derivado de `channel:write|workspace:admin|org:admin`), com nome + data formatada pt-BR por item; trocar de workspace recarrega as duas listas.
- FR-004 (restaurar em 1 clique): botão por item chama o `POST /channels/{id}/restore` do 187; sucesso move o canal para a lista ativa (ordenada como hoje) sem reload; falha mostra erro no padrão da página e mantém o item.
- FR-005 (contrato + piso): novo contrato DB em `flora-tests/contract/messaging.rs` (gated 403/200, isolamento, ordem, restore posterior) com lockstep de piso messaging 13→14 no oracle (`check_gate_integrity.py`) e no workflow (`rust.yml`); total 138→139.
- FR-006 (E2E/a11y/gates): `seed-flow.e2e.ts` exercita apagar → seção mostra → restaurar → canal volta, com auditoria axe da seção; gates do repo verdes.

## Out of Scope

- Purga física/retenção de excluídos (DEFER no assessment).
- Restore em massa; lixeira cross-workspace; toast de desfazer.
- Mudanças no POST restore, no DELETE ou nas permissões do 187.

## Assumptions

- A permissão de listar excluídos é exatamente a do restore (`channel:write` ou admins) — mesma fonte de verdade no servidor e derivação equivalente no cliente.
- `deleted_at` desc é a ordem útil (mais recentemente excluído primeiro); sem paginação neste ciclo (mesma escala da listagem viva atual).

## Success Criteria

- Contrato novo verde em PG18 descartável (gated + isolamento + ordem) e suíte messaging 187 sem regressão; oracle consistente com o piso final (139).
- E2E: fluxo apagar→seção→restaurar→canal visível com mensagens; axe sem achados na página com a seção visível.
- `bun run check`/`lint` + Vitest server verdes; gates Rust verdes.
