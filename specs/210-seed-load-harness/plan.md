# Plan 210 — Seed load harness

Base `github/dev@f345e2164d`. Sem toque em produto/CI.

1. `scripts/load/k6-flora-load.js`: portar o script do §5.6 do 031 trocando `BASE_URL/FLORA_TOKEN/ORG_ID` por `FLORA_LOAD_BASE_URL/FLORA_LOAD_TOKEN` (sem header de org — a org vem da sessão verificada), duração via `FLORA_LOAD_DURATION_SECS` montada como `${secs}s`, `MAX_VUS` via env com teto no runner.
2. `scripts/load/run-seed-load.sh`: guardas fail-closed da spec (ordem: ALLOW_LOAD → alvo → denylist prod → caps numéricos → token+fingerprint → k6 no PATH), `set -euo pipefail`, mkdir results, `k6 run --out json=...` com envs, `exit $?` do k6.
3. `scripts/load/README.md`: runbook completo com pré-condições, mint sem eco (`flora-mint-session` + select-org ou login), execução, leitura, `[NV]`, teardown.
4. `.gitignore`: `scripts/load/results/`.
5. `AGENTS.md`: ponteiro one-line na seção de comandos.
6. Verificação local: `bash -n`, `node --check` no JS, 5 sondas de recusa + 1 corrida com k6-stub em PATH (assert args/arquivo), `check_ci_path_policy.py` + oráculo (garantir que `scripts/load/` não quebra espelhos), fmt/clippy/test intactos (sem diff Rust).
