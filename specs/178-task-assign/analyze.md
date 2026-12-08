# Analyze — 178 (read-only)

- Spec×plan×tasks consistentes; política restrita a transições (self/unassign excluídos por desenho, registrados na spec).
- Risco principal: fixtures/fluxos existentes atribuindo sem a permissão — mitigados com T002 (seed/runtime Member) e varredura de fixtures que chamam POST/PATCH /tasks (notifications é o único ator não-Owner conhecido; suítes completas rodam antes do PR).
- Sem mudança de schema nem de frontend (follow-up: exposição de permissões à UI).
