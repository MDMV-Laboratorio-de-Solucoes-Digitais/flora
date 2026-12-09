# Analyze — 187 (read-only)

- Superfície contida: só channel_repository lê `channels` (search não indexa canais; WS resolve via find_by_id_in_tx).
- find_by_id_in_tx excluir apagados muda post/edit/delete-message para 404 em canal apagado — comportamento desejado e consistente com "canal invisível".
- Restore com channel:write (não delete): desfazer é escrita, não deleção; registrado na decision.
- Backfill: default FALSE preserva linhas existentes (migração aditiva).
