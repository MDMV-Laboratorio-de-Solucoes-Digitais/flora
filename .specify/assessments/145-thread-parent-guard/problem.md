# Problem - 145: Validação do pai de thread

1. **Integridade cross-tenant**: a FK `messages.thread_id` é global; um cliente pode gravar `thread_id` apontando para mensagem de outra organização. A resposta 201 funciona como oráculo de existência de UUID de mensagem alheia e persiste referência inválida.
2. **Cross-channel**: `thread_id` de mensagem de outro canal é aceito; a resposta nunca aparece na thread e o histórico fica inconsistente.
3. **Profundidade**: responder a uma resposta é aceito; o frontend particiona apenas raízes, então a resposta cai na seção de órfãs com a dica de "mensagem original indisponível", embora o pai exista.
4. **Pai excluído**: soft-delete do pai não impede novas respostas.
