# Test Roadmap — 183 my-permissions

Scope: FR-001..FR-005. Surfaces: HTTP (contrato DB) + UI (unit tests + build; E2E visual quando aplicável).

## Passos

1. Gates estáticos: fmt/clippy (api+tests), `check_gate_integrity.py` (rbac 7, total 136), frontend `bun run check` + Vitest server no projeto afetado. automatizável: sim.
2. Contrato: `cargo test -p flora-tests contract::rbac -- --ignored --test-threads=1` em PG18 descartável — novo caso /roles/me (canônico, wildcard→completo, legado→canônico, sem org:read→200, não-membro→403, isolamento cross-org). automatizável: sim.
3. UI: testes unitários do helper/store; demais superfícies via build verde + inspeção de código dos pontos de ocultação. E2E visual completo: [NV] explícito se não executado. automatizável: parcial.
4. Remoto: 4 required SUCCESS no head + ACR independente. automatizável: sim.

## Rollback

Reverter o merge em dev (endpoint aditivo; store/ocultações somem juntos). Sem migração.
