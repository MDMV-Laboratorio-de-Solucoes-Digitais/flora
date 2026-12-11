# Test roadmap — 210 UI de troca forçada de senha (spec 192)

- Escopo/IDs: spec 192 FR-001…008 (follow-up da spec 191/#795) + abertura §3 (drenagem: zero PRs; #797 já mergeado pelo SWE; herança: nenhuma herdável).
- Pré-condições: worktree própria de `github/dev@7b13fa0a4`; PG18 descartável p/ captura; Chromium p/ projeto client.
- Superfícies: browser real (headless) — login, página nova, guard do `(app)`; backend consumido sem mudança.
- Rollback: revert do merge (mudança só frontend, aditiva).

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `bun install --frozen-lockfile && bun run check && bun run lint` | 0 erros; lint PASS | sim |
| 2 | `bun run test:unit -- --run --project server` | 153 passed | sim |
| 3 | `bun run test:unit -- --run --project client` | 24 passed (login sinalizado + página: guards/validações/401/sucesso/persistência) | sim |
| 4 | `bun run build` | build OK | sim |
| 5 | Captura real headless (`capture.mjs`): bootstrap → provisiona membro → login UI → `/change-password` → troca → `/select-org`; relogin nova sem flag, inicial 401 | CAPTURE PASS + PNGs em /tmp/opencode/210-shots | sim |
| 6 | `python3 scripts/ci/check_gate_integrity.py` | PASS (160 pisos intactos) | sim |
| 7 | Sondas read-only prod (abertura) | `ok=true` 7/7 | sim |
| 8 | Tríade no PR: CI head exato + ACR | required SUCCESS; sem blocker | parcial (ACR) |
