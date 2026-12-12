# Checklist — 205 responsável no import pela UI

- [x] FR-001 Seletor visível só com `canWriteTasks`, opções de `assigneeOptions`, vazio = nenhum
- [x] FR-002 Injeção só onde falta a chave; explícito/`null` preservados (unitário)
- [x] FR-003 Sem seleção = payload verbatim; CSV intocado (diff mostra só o handler JSON)
- [x] FR-004 Nenhum arquivo backend no diff; e2e prova a atribuição ponta a ponta
