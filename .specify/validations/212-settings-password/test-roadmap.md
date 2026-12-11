# Test roadmap — 212 troca voluntária de senha em settings (spec 194)

- Escopo/IDs: spec 194 FR-001…006 (follow-up das specs 191/192, destravado pela 193) + abertura §3 sem drenagem dev (0 PRs; #803 já mergeado pelo SWE).
- Pré-condições: worktree própria de `github/dev@b5447a612`; Chromium p/ projeto client; API local + PG18 descartável p/ captura.
- Superfícies: browser real (headless) — settings, seção nova, fluxo forçado como regressão.
- Rollback: revert do merge (só frontend; campo persistido novo lê `null` em payloads antigos).

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `bun install --frozen-lockfile && bun run check && bun run lint` | 0 erros; lint PASS | sim |
| 2 | `bun run test:unit -- --run --project server` | 153 passed | sim |
| 3 | `bun run test:unit -- --run --project client` | 29 passed (5 novos da seção + regressão da página forçada) | sim |
| 4 | `bun run build` | build OK | sim |
| 5 | Captura real headless (`capture.mjs`): login sinalizado → forçada → org auto-seleciona → `/settings` → troca voluntária → confirmação; relogin final sem flag, anterior 401 | CAPTURE PASS + PNGs em /tmp/opencode/212-shots | sim |
| 6 | `python3 scripts/ci/check_gate_integrity.py` | PASS (161 pisos intactos) | sim |
| 7 | Sondas read-only prod (abertura) | `ok=true` 7/7 | sim |
| 8 | Tríade no PR: CI head exato + ACR | required SUCCESS; sem blocker | parcial (ACR) |
