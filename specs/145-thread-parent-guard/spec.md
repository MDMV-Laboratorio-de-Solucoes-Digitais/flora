# Spec - 145: Validação do pai de thread ao responder

- **FR-001**: `POST /channels/{id}/messages` (e `SendMessage` no WebSocket) com `thread_id` inexistente, de outra organização, de outro canal, excluído ou que seja resposta retorna 422 (WS `INVALID_THREAD`) e não cria mensagem. com `thread_id` inexistente, de outra organização, de outro canal, excluído ou que seja resposta retorna 422 e não cria mensagem.
- **FR-002**: `thread_id` válido (raiz ativa, mesma org/canal) continua retornando 201 e gerando a resposta notificada.
- **FR-003**: contratos DB cobrem os cinco casos (inexistente, soft-deleted, cross-org, cross-channel, aninhada) e confirmam ausência de linha.
- **FR-004**: gate de integridade (`check_gate_integrity.py`) reflete os novos pisos (messaging 11, 101 total).

## Não-objetivos
Mudanças de schema, trigger de banco, realtime, UI.
