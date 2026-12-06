# Analyze - 162 (read-only)

- **Consistência FR×T**: FR-001/002→T001; FR-003/004/005→T002; FR-006/007→T003; FR-008→T004; SC-001..003→T005/T006. Sem FR órfão.
- **Conflitos**: nenhum. Compatibilidade: default 0 muda a chave atrás de proxy até o operador setar hops=1 (FR-008 documenta; aceito como fail-closed).
- **Gates**: nenhum floor de DB alterado (sem teste `#[ignore]` novo); required checks intactos; `check_gate_integrity.py` deve seguir PASS.
- **R6/taskstoissues**: issues GitHub por T### criadas via `gh` (prefixo `162-trusted-proxy-rate-limit-T###`) antes do PR; mapping no corpo do PR.
