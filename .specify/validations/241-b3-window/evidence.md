# Evidence — janela B3: troca dos contextos required (2026-12-14)

Pré-condições: spec 227 em `main` via promoção #962 (merge SWE `3f1569b361d3` às 22:50:38Z); agregadores verdes no #964 e no #962; flip+canário verdes (Q7).

| Passo | Ação | Saída observada | Result |
|---|---|---|---|
| 1 dry-run | dispatch `branch-protection-switch.yml` (default `apply=false`, run 49413201936) | dev+main: live `[db-tests,dependency-review,frontend-build,rust-build]` → desired `[ci-gate,rust-gate]`; payloads impressos com `enforce_admins: true` e demais campos preservados | PASS |
| 2 apply | dispatch com `apply=true` (run 49413351299) | preflight dos dois payloads → `PUT applied for dev`, `PUT applied for main` → SUCCESS | PASS |
| 3 verificação | dispatch `branch-protection-audit.yml` (run 49413432067, `check_gate_integrity.py --remote`) | `gate-integrity: PASS` — `dev: live required contexts match`, `main: live required contexts match` | PASS |

Conclusão: contextos required de `dev` e `main` são agora exatamente `[ci-gate, rust-gate]` (ordenação da API), com as demais configurações de proteção preservadas pelo rebuild explícito do payload (`scripts/ci/branch_protection_switch.py`, provado localmente com `gh` fake na spec 227). Rollback: dispatch com os 4 contextos antigos (payload anterior documentado no run de dry-run 49413201936) ou PUT equivalente.

Restam do checklist Seed: NC-3 (painel do Coolify; API rejeita troca de build_pack/registry), IdP Zitadel (nenhuma credencial no cofre — reverificado por nomes nesta janela), carga `[EV]` (sem `docker stats`/host estável).
