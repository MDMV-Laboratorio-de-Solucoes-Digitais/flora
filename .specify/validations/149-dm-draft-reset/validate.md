# Validate - 149: Rascunho de DM não vaza entre conversas

- **Data**: 2026-12-03 · **Veredito**: go
- **Status**: PASS local; `[NV]` CI remoto no head do PR, ACR independente e promoção `dev -> main`.
- **Escopo**: FR-001..FR-005 (limpar rascunho em `selectConversation`, `openConversation` e auto-select de `refresh`; preservar no-op/falha; e2e de regressão; sem backend).
- **Evidência**: `.specify/validations/149-dm-draft-reset/evidence.md` e `test-roadmap.md`.

## Gates executados

| Gate | Resultado |
|---|---|
| `bun run check` | 4920 arquivos, 0 erros/0 warnings |
| `bun run lint` | Prettier limpo; ESLint sem issues |
| `bun run test:unit -- --run --project server` | 26 arquivos / 117 testes |
| `bun run build` | SSR + client ok |
| Playwright alvo (isolated PG18) | 4 passed (6.5m); `/dms (conversation selected)` sem achados |
| `check_gate_integrity.py` | PASS, 12 legs / 107 contratos |
| `check_deploy_workflows.py` | PASS |
| `cargo fmt --all -- --check` | exit 0 |

## Riscos residuais

- A troca de conversa (abertura e clique na lista) descarta o rascunho; o passo 7b do e2e cobre Bob → Carol, Carol → Bob e o no-op da mesma conversa (que preserva o rascunho). Rascunhos por conversa, se desejados no futuro, serão uma feature separada (mapa por conversation id).
- `refresh` é exercitado apenas no mount; a regra é coberta pelo helper compartilhado e por inspeção (não há gatilho de UI dedicado).
- Sem mudança de backend/API/migration; risco restrito ao componente e ao smoke.
- **[NV]**: CI remoto, ACR, promoção e deploy.

## Rollback

Revert do merge em `dev`; sem dados ou migrations.
