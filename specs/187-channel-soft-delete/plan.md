# Plan — 187

1. Migração `20261209000001_channel_soft_delete.sql`.
2. `models/channel.rs`: campos is_deleted/deleted_at (+construtor).
3. `repositories/channel_repository.rs`: SELECTs com `NOT is_deleted`; delete_in_tx vira soft (UPDATE); novo restore_in_tx; pool delete() idem soft.
4. `routes/channels.rs`: rota POST /{id}/restore (channel:write); DELETE inalterado externamente.
5. Contrato: estender o caso de delete (preservação + restore + 404s) — decidir teste novo vs extensão; ajustar floor se novo.
6. Gates; PR; ACR; merge; promoção.
