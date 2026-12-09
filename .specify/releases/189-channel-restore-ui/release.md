# Release — 189 (documental 0.37.11 -> 0.37.12)

- FR-001/FR-002 (specs/189-channel-restore-ui/spec.md): `GET /api/v1/channels?workspace_id=...&deleted=true` passa a listar canais soft-deleted do workspace (somente para membros com `channel:write|workspace:admin|org:admin`, gate via `ensure_any_permission_in_tx`), ordenados por `deleted_at desc`; `ChannelResponse.deleted_at` exposto (null em canais vivos). Sem `deleted=true`, listagem viva intacta.
- FR-003/FR-004: UI de Canais ganha seção "Canais excluídos" (nome + data pt-BR) visível apenas para quem pode restaurar; botão Restaurar chama `POST /channels/{id}/restore` (187) e devolve o canal à lista ativa com mensagens intactas; falha mostra erro no padrão da página.
- FR-005/FR-006: contrato DB `db_deleted_channels_listing_gated_and_isolated` (mensagens, gated 403/200 + isolamento + ordem + round-trip restore) com lockstep de piso messaging 13→14 (oracle + workflow; total 139). E2E seed-flow cobre apagar→seção→restaurar com axe WCAG 2.2 AA na seção.
- Sem migração nova, sem mudança no POST restore/DELETE/permissões do 187, sem purga/retenção.
- Rollback: reverter o merge commit no `dev`. Sem migração de dados. Version bump/tag permanecem decisões SWE.
