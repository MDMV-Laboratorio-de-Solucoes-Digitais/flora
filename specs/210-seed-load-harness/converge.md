# Converge 210 — Seed load harness (append-only)

- Spec/plan/tasks/analyze convergidos sem desvio de comportamento: o diff final é exatamente o desenho aprovado (script portado do §5.6 do 031 com C2, runner fail-closed, runbook, gitignore, ponteiro no AGENTS).
- Única adaptação além da transcrição literal: o header `X-Organization-ID` do script original do 031 foi removido — a org vem da sessão verificada do token (header não é input de autorização desde o ciclo 012; a fiação 209 tornou tokens org-scoped emitíveis no login). Registrado no runbook.
- Comportamento preservado declarado: nenhum arquivo de produto, workflow, piso ou check muda; `scripts/load/` é domínio `unknown` no path-filter (força jobs advisory, nunca silencia) — path-policy PASS e oráculo PASS (166) provam ausência de drift.
- Pendente nesta data: CI remoto no head exato e ACR independente (tríade do PR). A corrida real (host 2vCPU/4GB + gerador off-box) segue `[NV]` escalada §7(a) com o comando exato no runbook; o restante do pacote Seed (tag/release, flip RLS ADR-0006, envs de bootstrap em produção) segue com o SWE.
