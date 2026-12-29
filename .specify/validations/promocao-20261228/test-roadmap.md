# Test roadmap — promoção dev → main 2026-12-28

**Escopo:** pacote documental para `dev` preparando a promoção Tier 4 (`dev → main`) com o kit visual MDMV, os três PRs
mergeados em `dev` (#992 deps/build, #993 docs/estado, #994 tela de jobs da fábrica) e a
nota de estado do ciclo. O merge em `main` é do SWE e dispara deploy; este PR não o executa.

**Pré-condições:** `main` ancestral de `dev`; PRs #992/#993/#994 com required contexts verdes
no head exato e mergeados; worktree `.specify/queue/worktrees/promotion-media-20261228`;
sem push/merge direto em `main`; sem credenciais no diff.

| # | Ação | Resultado esperado | Automatizável? | Superfície |
|---|---|---|---|---|
| 1 | `git merge-base --is-ancestor origin/main origin/dev` | exit 0 (sem reconciliação pendente) | Sim | CLI |
| 2 | `git diff --stat main...HEAD` e conferir relação de PRs | conteúdo dos 3 PRs + kit/estado; sem código inesperado | Sim | CLI |
| 3 | `git diff --check` | RC 0 | Sim | CLI |
| 4 | renderizar kit 9 páginas 1400×900 e conferir overflow | 0 overflows; identidade MDMV | Sim | renderer + headless |
| 5 | revisar screenshots referenciados (`screenshots/` da 229) | 4 PNGs reais 1400×900, sem PII | Sim | visual |
| 6 | checks do PR de promoção no head exato | `ci-gate` e `rust-gate` verdes (recheck imediato) | Sim | GitHub Actions |
| 7 | ACR independente do pacote de promoção | advisory sem blockers | Semi | subagente contexto limpo |
| 8 | escalar ao SWE | link do PR verde + resumo do deploy [NV] | Manual | relatório |

**Rollback:** fechar o PR de promoção sem merge; se o SWE já tiver promovido, reverter o merge
em `main` e redeploy da tag anterior (Tier 4). Nenhuma migração de dados no pacote.

**Mídia:** `docs/media/promocao-20261228/` (kit.json + 9 specs/HTML/PNG) e screenshots reais
da feature 229 referenciados por raw URL do branch `dev`.
