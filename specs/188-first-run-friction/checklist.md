# Checklist — 188

- [x] R1 citado: assessment `188-prod-first-run-friction` com `Verdict: go`
- [x] Supersessões nomeadas (121 `system` fora de escopo; 007/008 seleção manual) e invariantes preservadas (135 `409`, autoridade tenant)
- [x] clarify resolvido por defaults registrados em Assumptions (sem marcadores pendentes)
- [ ] Testes RED escritos antes da implementação (theme, organizations, members)
- [ ] Implementação só-frontend conforme FR-001…FR-005 (zero backend/migration)
- [ ] `bun run check`/`lint`/`build` + Vitest `server` verdes
- [ ] E2E `seed-flow` atualizado (auto-seleção + erro de membro) e axe sem achados
- [ ] Gates Rust/oracle verdes sem alteração de pisos
- [ ] Roadmap executado com evidência + capturas pareadas (`.specify/validations/188-first-run-friction/`)
- [ ] ACR independente; PR para `dev` com tríade; promoção `dev→main` escalada ao SWE
