# Analyze - 163 (read-only)

- **Consistência FR×T**: FR-001/002/005/006→T001/T002; FR-003/004→T003; SC-001/002→T004; FR-007→T005. Sem FR órfão.
- **Conflitos**: nenhum. ADR-0001 ("static /metrics") resolvida por emenda datada no mesmo PR (regra de drift da própria ADR), alinhada à research 035.
- **Gates**: sem teste `#[ignore]` novo (floors intactos); `check_endpoints.py` consome só status 200 (compatível); required checks inalterados.
- **R6/taskstoissues**: issues GitHub por T### via `gh` com prefixo `163-real-metrics-T###`, antes da implementação.
