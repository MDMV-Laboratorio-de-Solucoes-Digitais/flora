# Test roadmap 225 — landing host-split

- [ ] Passo 1 (unit): `bun run test:unit -- --run --project server tests/unit/hostRouting.test.ts` → matriz host×pathname verde.
- [ ] Passo 2 (gate frontend): `bun run check && bun run lint` → 0 erros.
- [ ] Passo 3 (build+preview): `bun run build`; preview do worktree; `curl -H 'Host: flora.mdmv.qzz.io' /` → 302 p/ `/login`; `Host: flora.mdmv.com.br` → 200 landing + href absoluto no CTA; `/callback` 200 nos dois hosts.
- [ ] Passo 4 (capturas headless Chromium, preview do worktree): antes = prod viva flora.mdmv.qzz.io (landing na raiz); depois = preview com Host .com.br (landing) e Host qzz.io (login) → PNGs em `captures/`.
- [ ] Passo 5 (oráculo): `python3 scripts/ci/check_gate_integrity.py` na raiz → inalterado (nenhum piso novo).

Rollback: revert do PR; preview local descartável.
