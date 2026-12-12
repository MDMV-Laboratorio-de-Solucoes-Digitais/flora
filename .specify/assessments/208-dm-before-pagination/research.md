# Research — 208 DM before pagination

Diagnóstico read-only em `github/dev@3609a901a4` (subagente explore, refs relativas à árvore):

- Backend de DMs quase completo: 11 rotas (`flora-api/src/routes/dms.rs:337-364`), unread/presence/read/edit/delete/attachment, WS `New/Updated/Deleted`, contratos `db_dm_*`.
- **Lacuna concreta**: listagem retorna as *últimas* N (`flora-core/src/repositories/dm_repository.rs:283-300`, DESC+LIMIT) e só há cursor forward `after` por id UUIDv7 (`dms.rs:46-51,546-588`; repo `:310-335`). Frontend carrega `limit=50` (`apps/frontend/src/lib/api/dms.ts:133`) sem load-older — mensagens além das últimas 50 são inalcançáveis pela UI.
- Candidatos alternativos do pacote Seed avaliados e rejeitados neste ciclo: fiação IdP→tenant (claim shape `[NV]`, risco auth médio, 192/3125); harness de carga (validação depende de host 2vCPU/4GB externo `[NV]`, 192/3125); preparação SECURITY DEFINER ADR-0006 (risco alto, flip Tier 4, 90/3125); persistência de auditoria (144/3125, ciclos anteriores).
