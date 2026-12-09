# Analyze — 182 (read-only)

- Causa raiz ao vivo: poll saía na 1ª tentativa (`is_pending` não cobria `in_progress`); teto de 600s também apertado vs proofs de ~4.3min — o fix cobre ambos sem tocar a aceitação do proof.
- Risco de regressão: self-test de `check_gate_proof` (anos de casos) e mutações de `check_deploy_workflows` são a rede; ambos rodam localmente antes do PR.
- Fora de escopo: aggregador `if:always()` e trust pools (Tier-4 restantes, ADR próprio).
