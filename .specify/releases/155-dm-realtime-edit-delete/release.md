# Release - 155

**Versão proposta:** `0.30.0 -> 0.31.0` (minor; novo comportamento observável).

## Changelog

### Added
- `DirectMessageUpdated`/`DirectMessageDeleted` no hub e no WS.
- Publicação best-effort após PATCH/DELETE commitados.
- Listeners de update/delete no cliente; página `/dms` aplica badge “editada”, remove linha e recalcula preview.
- E2E: Bob edita e exclui; Alice observa sem reload.

### Changed
- Nenhum contrato REST/DTO alterado; canais inalterados.

### Fixed
- Nenhum bug de produção.

## Referências
FR-001..FR-006, T001..T007, evidência/validate.

## Riscos residuais
- Single-node hub; evento perdido exige recarga.
- Edição/exclusão em tempo real não cobre histórico/presença.

## Rollback
Reverter merge; sem migration/dados; clientes antigos ignoram os novos tipos.