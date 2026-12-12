# Validate — 228 Seed load harness (spec 210) (R4)

**Veredito: aprovado** (instrumento provado por sondas; medição real segue `[NV]` escalada).

- [x] FR-001: script k6 com thresholds do 031 A1/A2 (`p(95)<300`, `p(99)<1000`, `failed<0.01`, `checks==1`), `discardResponseBodies`, sem `sleep()`; sintaxe válida via `node --check`.
- [x] FR-002: recusas provadas para `ALLOW_LOAD` ausente, alvo de produção, `RATE` acima do cap, duração não numérica e k6 ausente — todas rc=2 sem executar o k6.
- [x] FR-003: token nunca impresso — stdout mostra apenas `sha256:<12 hex>` (grep do token no stdout = 0 ocorrências nas sondas).
- [x] FR-004: corrida com stub grava `results/k6-<ts>.json` (dir gitignored, `git check-ignore` casa) e propaga exit 99 do k6.
- [x] FR-005: runbook com pré-condições (host 2/4 real, caps enforced, gerador off-box), mint sem eco, regra de rotulagem `[NV]` e teardown.
- [x] FR-006: nenhum diff em produto/workflows/pisos (diff = só `scripts/load/` + `.gitignore` + ponteiro no `AGENTS.md`); path-policy e oráculo PASS.
- [ ] CI remoto GREEN no head exato + ACR independente — pendentes até o PR.
- [NV] Corrida real de carga: exige host 2 vCPU/4 GB + gerador off-box com k6 instalado (comando exato no runbook) — passo escalado §7(a), oportunidade de automação registrada na evidence.
