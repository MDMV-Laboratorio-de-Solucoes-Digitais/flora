# Clarify — 134: files na transação tenant

**Status**: concluído · **Data**: 2026-12-01

## Decisões

1. **Upload e transação**: o streaming dos bytes não pode manter a `TenantTx` aberta. A implementação separa `stage_upload` (storage/sniff) de `persist_staged_upload_in_tx` (metadata/quota). A transação de escrita abre somente depois do staging.
2. **Métodos de repositório**: `FileRepository` recebe `find_by_id_in_tx`, `find_by_workspace_id_in_tx`, `create_with_quota_in_tx` e `soft_delete_in_tx`. Não há outra implementação de produção; a trait é o seam correto para o `FileService` reutilizar o executor tenant.
3. **Escopo de RLS**: policies/FORCE, roles PG, connection string e ativação em runtime permanecem fora deste ciclo e sob autorização SE (ADR-0006). A prova é descartável, com mutação e cleanup.
4. **Compatibilidade**: nenhum DTO, rota, status, header, limite, quota, storage path ou mensagem de erro público muda. O piso `files=8` e o gate 11/92 permanecem.

## Perguntas não bloqueantes

Nenhuma. A única decisão de governança pendente (ativar policies em runtime) é Tier 4 e não impede o incremento.
