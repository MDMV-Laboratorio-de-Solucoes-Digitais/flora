# Analyze — 182 (read-only)

- Causa raiz dupla observada ao vivo (deadline 0s + teto 600s vs proofs de ~4.3min): o fix cobre as duas sem tocar a aceitação do proof.
- Risco de regressão: self-test de `check_gate_proof` (anos de casos) e mutações de `check_deploy_workflows` são a rede; ambos rodam localmente antes do PR.
- Fora de escopo: aggregador `if:always()` e trust pools (Tier-4 restantes, ADR próprio).
