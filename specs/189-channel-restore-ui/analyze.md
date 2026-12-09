# Analyze — 189 (read-only)

- **Gate antes dos dados**: no ramo `deleted=true`, membership (existente) → workspace/org (existente) → `ensure_any_permission_in_tx(CHANNEL_WRITE_PERMISSIONS)` → leitura. Nenhum nome de excluído sai para viewer/não-membro; o cliente espelha com `canRestoreChannel` derivado do mesmo conjunto, mas a autoridade é o servidor.
- **DTO aditivo**: `deleted_at: null` em vivos não quebra consumidores atuais (frontend antigo ignora campo novo; novo lê null). Undo de compat não necessário.
- **Restore intocado**: FR-004 do 187 permanece a única escrita; o ramo novo é leitura — superfície de risco limitada a vazamento de listagem, coberto pelo contrato (403 viewer + isolamento).
- **Lockstep de piso**: teste novo em `contract::messaging` exige `FLOORS.messaging` 13→14 no oracle E `run_leg messaging … 14` no `rust.yml` no mesmo PR (total 138→139); sem isso o gate acusa mismatch.
- **Consistência FR↔T↔SC**: FR-001→T002/T003; FR-002→T002/T004; FR-003/FR-004→T004; FR-005→T001/T003; FR-006→T005/T006. Nenhum FR sem tarefa.
- **Rate-limit E2E**: o fluxo novo roda dentro do seed-flow existente; posicionar o passo de restore junto ao delete já exercitado, sem boots extras no primeiro minuto (lição do 188).
