# Checklist — 227 ci aggregator (B3)

- [ ] ci-gate/rust-gate com `if: always()` e lógica só em env (sem if de step)
- [ ] dependency-review skipped aceito apenas fora de PRs
- [ ] Oráculo + canários (+self-tests) verdes; workers seguem validados
- [ ] Nenhum worker alterado (diff só adiciona jobs no fim dos arquivos)
- [ ] Switch workflow dry-run por default; PUT preserva demais campos da proteção
- [ ] Canário no PR: agregadores SUCCESS antes de qualquer merge
