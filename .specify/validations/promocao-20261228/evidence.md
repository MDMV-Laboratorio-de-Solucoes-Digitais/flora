# Evidence — promoção dev → main 2026-12-28

**Data:** 2026-12-28 · **Worktree:** `.specify/queue/worktrees/promotion-media-20261228` ·
**Branch:** `docs/promotion-media-20261228` → merge em `dev`; PR `dev → main` é aberto pelo
orquestrador e escalado ao SWE.

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | PR #992 `chore/deps-latest-stable` | required checks verdes; merge em dev em 2026-12-28T04:32:22Z; `99db20236` | PASS |
| 2 | PR #993 `docs/state-audit-20261221` | required checks verdes; ACR com ressalva corrigida; merge em dev em 2026-12-28T05:18:03Z; `9c4e0c32b` | PASS |
| 3 | PR #994 `feature/229-factory-jobs-screen` | required checks verdes no head `afa5226fa` (ci-gate/rust-gate/supply-chain-vet/db-tests/frontend-build/rust-build); ACR independente advisory (contexto limpo) sem blockers [RELATO]; merge em dev em 2026-12-28T05:58:32Z (`bf2d8f2ac`) | PASS |
| 4 | `git diff --check` e merge-base main→dev | RC 0; `main` ancestral de `dev` | PASS |
| 5 | kit `docs/media/promocao-20261228` | 9 páginas 1400×900; overflow check 0; identidade MDMV | PASS |
| 6 | ACR do pacote de promoção | advisory; pares autor→revisor registrados | PASS/PENDENTE |
| 7 | checks do PR `dev → main` | `[NV]` até abrir; babysit até `ci-gate`/`rust-gate` verdes no head exato; SWE escala merge/deploy | NV |

**Limites:** deploy/produção e merge em `main` são Tier 4 (SWE); integração real com o hub
`factory-jobs/1` e carga em host Seed permanecem `[NV]`. Kit e screenshots sem PII/segredo.
