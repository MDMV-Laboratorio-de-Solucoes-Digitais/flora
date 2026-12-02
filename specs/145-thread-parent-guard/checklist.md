# Checklist - 145

- [x] FR-001..FR-004 mapeados.
- [x] Fail-closed, sem vazar existência (mesma mensagem para todos os casos).
- [x] Sem schema/migrations; contratos reutilizam fixtures de `messaging.rs`.
- [x] Pisos de CI atualizados junto com os testes (gate integrity prova).
- [x] Rollback: revert do merge; validação volta a aceitar referências inválidas.
