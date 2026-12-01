# Problem — 141: Gestão de mensagens do próprio autor e autoria escopada à organização

1. **Paridade API↔UI ausente**: o backend permite ao autor editar e excluir a própria mensagem (`channels.rs`, rotas `PATCH`/`DELETE`), e o realtime já entrega `MessageUpdated`/`MessageDeleted`, mas o chat não expõe nenhum controle. O usuário precisa de outro canal para corrigir um erro de digitação; a capacidade existe e não é alcançável.
2. **Sinal de edição perdido**: o campo `is_edited` existe na resposta HTTP e nunca é mapeado/renderizado, então uma mensagem editada por outra via (API/agente) fica indistinguível.
3. **Vazamento de metadado cross-org**: o enriquecimento de autor não é escopado pela organização da sessão nem executado dentro da transação tenant; uma linha legada com `sender_id` de outra organização devolve `sender_name`/`sender_avatar_url` alheios.
