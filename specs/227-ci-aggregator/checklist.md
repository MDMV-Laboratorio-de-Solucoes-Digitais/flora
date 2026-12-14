# Checklist — 227 ci aggregator (B3)

- [x] ci-gate/rust-gate com `if: always()` e lógica só em env (sem if de step)
- [x] dependency-review skipped aceito apenas fora de PRs
- [x] Oráculo + canários (+self-tests) verdes; workers seguem validados
- [x] Nenhum worker alterado (diff só adiciona jobs no fim dos arquivos)
- [x] Switch workflow dry-run por default; PUT preserva demais campos da proteção
- [x] Canário no PR: agregadores SUCCESS antes de qualquer merge
