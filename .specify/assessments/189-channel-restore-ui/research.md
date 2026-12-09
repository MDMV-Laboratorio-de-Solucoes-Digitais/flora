# Idea Research: Restaurar canal excluído pela interface

- **Slug**: 189-channel-restore-ui
- **Created**: 2026-12-09
- **Evidence confidence (overall)**: high — backend e superfícies lidos direto no código em `1adc52f88` (2026-12-09); runtime E2E fica para a execução do roadmap.

Pergunta decisória: a descoberta de excluídos pode sair só com leitura gated reusando o restore existente, sem nova superfície de escrita?

## Users & Demand

- Quem apaga canal por engano hoje não tem caminho na UI: o canal some da lista e só volta via chamada API direta com o UUID — [EV] `specs/187-.../spec.md` FR-004 + ausência de listagem de excluídos no repo (abaixo). (confidence: high)

## Prior Art

- 187 entregou: migração `is_deleted/deleted_at`, DELETE soft, `POST /channels/{id}/restore` com `channel:write|workspace:admin|org:admin`, contrato messaging provando preservação + round-trip — [source: `specs/187-channel-soft-delete/spec.md:29-39`] (confidence: high)
- 185 entregou a UI de gerenciar/apagar canal na página de canais (`deleteChannel`, confirmação em duas etapas) — [EV] `apps/frontend/src/routes/(app)/channels/+page.svelte:169-189,311-332` (confidence: high)

## Market & Context

- Custo de não fazer: restore existe mas é invisível — o arrependimento vira suporte manual/DB direto, apesar de os dados estarem preservados — [INF] (confidence: high)

## Data & Constraints

- Não existe endpoint de listagem de excluídos: repo tem `find_deleted_in_tx` por id (`channel_repository.rs:143-157`) e `restore_in_tx` (`:173-183`); listagens filtram `NOT is_deleted` (`:34-36,55-57,105,198-213`) — `[EV]` (confidence: high)
- `GET /channels?workspace_id=` exige membership da org (`channels.rs:277-299`); o gate de restore é `ensure_any_permission_in_tx` com `CHANNEL_WRITE_PERMISSIONS` antes do lookup deleted-only (403 viewer/não-membro, 404 não-excluído) — [EV] `channels.rs:512-530` (confidence: high)
- Frontend já deriva o mesmo conjunto de permissões (`canCreateChannel` = channel:write|workspace:admin|org:admin) via `permissionStore` — [EV] `channels/+page.svelte:28-31,41-44` (confidence: high)
- `ChannelResponse`/`ApiChannel` hoje não expõem `deleted_at` (DTO em `channels.rs:94`, `mappers.ts:3-9`) — campo aditivo necessário para mostrar "excluído em …" (confidence: high)
- Piso messaging = 13 contratos DB; teste novo exige lockstep no oracle/workflow (regra da casa) — [EV] `scripts/ci/check_gate_integrity.py` (confidence: high)

## Evidence Against the Idea

- Descoberta sem gate vazaria nomes de canais excluídos a viewers — mitigação: mesma permissão do restore na listagem (403), nunca listagem aberta — [INF a partir de `channels.rs:515-521`] (confidence: high)
- Purga física destrutiva sem política de retenção decidida: fora de escopo (NC-3) (confidence: high)

## Gaps & Open Questions

- NC-1 respondida: ramo gated na listagem existente (`deleted=true`) com a mesma permissão do restore.
- NC-2 respondida no shape: sidebar da página de canais (mesmo lugar do delete).
- NC-3 respondida: purga DEFER (matriz do decide).

## Sources

- Código/spec do repo @ `1adc52f88` (arquivos citados inline); nenhum fetch externo.
