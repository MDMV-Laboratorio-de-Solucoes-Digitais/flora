# Test roadmap — 228 Seed load harness (spec 210)

Head sob teste: `feat/228-seed-load-harness` (base `github/dev@f345e2164d`).
Pré-condições: bash, node (só para `--check` de sintaxe); k6 **ausente** de propósito nas sondas de recusa e presente como stub apenas na sonda de fiação.
Rollback: remover `scripts/load/` (nenhum runtime/check depende dele).

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `bash -n scripts/load/run-seed-load.sh` + `node --check` (cópia `.mjs`) do script k6 | sintaxe válida (rc 0) | sim |
| 2 | Recusa sem `ALLOW_LOAD=1` | rc=2, k6 não executa | sim |
| 3 | Recusa com alvo `https://flora-api.mdmv.qzz.io` sem `ALLOW_PROD_LOAD=1` | rc=2 | sim |
| 4 | Recusa com `FLORA_LOAD_RATE=999` e com `FLORA_LOAD_DURATION_SECS=abc` | rc=2 (cap/faixa) | sim |
| 5 | Recusa sem k6 no PATH (token presente) | rc=2; stdout mostra só fingerprint `sha256:…`, nunca o token | sim |
| 6 | Corrida com k6-stub em PATH (`ALLOW_LOAD=1`, alvo 127.0.0.1, results em dir temporário) | rc=0; stub recebe `run --out json=<results>/k6-<ts>.json <script>` + envs `FLORA_LOAD_*`; arquivo criado; token ausente do stdout | sim (stub — fiação, não medição) |
| 7 | Stub com exit 99 | runner propaga rc=99 | sim |
| 8 | `python3 scripts/ci/check_ci_path_policy.py` + `check_gate_integrity.py` | PASS (166) — `scripts/load/` não quebra espelhos | sim |
| 9 | Corrida real de carga (2 vCPU/4 GB + gerador off-box) | thresholds A1/A2 do 031 | **não** — host externo `[NV]`, comando exato no runbook; nunca Path PASS local |

Evidência em `evidence.md`; passo 9 vira escalonamento §7(a) com oportunidade registrada, nunca PASS por conta própria.
