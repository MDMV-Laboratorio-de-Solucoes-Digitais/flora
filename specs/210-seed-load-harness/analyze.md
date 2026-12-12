# Analyze 210 — Seed load harness (gate pré-implementação, read-only)

Cobertura FR→T:
- FR-001 → T001 (script portado do §5.6/031 com thresholds A1/A2 e C2) ✓
- FR-002/FR-003/FR-004 → T002 (guardas na ordem especificada, fingerprint, `--out` gitignored, exit propagado) + T005 (sondas por guarda) ✓
- FR-005 → T003 (runbook com pré-condições/regra `[NV]`/teardown) ✓
- FR-006 → escopo T001–T004 não toca produto/CI; T006 prova com path-policy/oráculo ✓

Consistência: defaults e tetos derivam dos números do 031 (rate 5, 30s, VUs 5/40, p95<300/p99<1000/<1%); caps do runner são tetos de segurança estritamente acima dos defaults, nunca afrouxamento dos thresholds. Remover o header `X-Organization-ID` do script original é correto no código atual (org vem da sessão verificada — header não é input de autorização) e registrado no runbook. `scripts/load/` é domínio `unknown` para o path-filter dos jobs advisory (força execução, nunca silencia) — comportamento desejado; o espelho shared/docs do `check_ci_path_policy.py` não enumera `scripts/load/`, verificado em T006. Nenhum path colide com sessões preservadas.

Veredito: consistente — liberar para implement (T001→T007). `[NV]` assumido e declarado: instalação do k6 e corrida real em alvo 2vCPU/4GB com gerador off-box são passos do operador/SWE, fora deste ciclo.
