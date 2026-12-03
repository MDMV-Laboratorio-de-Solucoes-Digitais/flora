# Validate - 148: Mensagens diretas na navegação autenticada

- **Data**: 2026-12-03 · **Veredito**: go
- **Status**: PASS local; `[NV]` CI remoto no head do PR, ACR independente e promoção `dev -> main`.
- **Escopo**: FR-001..FR-004 (item de sidebar, estado colapsado, preservação dos guards/itens, smoke + axe).
- **Evidência**: `.specify/validations/148-dms-navigation/evidence.md` (tabela comando → saída), `captures/{04-dms-sidebar,04b-dms-sidebar-collapsed,05-dms-page,13-sidebar-collapsed}.png` e `test-roadmap.md`.

## Gates executados

| Gate | Resultado |
|---|---|
| `bun run check` | 4920 arquivos, 0 erros/0 warnings |
| `bun run lint` | Prettier limpo; ESLint sem issues |
| `bun run test:unit -- --run --project server` | 26 arquivos / 117 testes passed |
| `bun run build` | SSR + client ok |
| Playwright alvo (isolated PG18) | 4 passed (2.8m); `/dms` sem achados axe |
| `check_gate_integrity.py` | PASS, 12 legs / 107 contratos |
| `check_deploy_workflows.py` | PASS |
| `cargo fmt --all -- --check` | exit 0 |

## Riscos residuais

- Sem mudança de backend/API/migration; o risco é restrito ao markup da sidebar e ao smoke.
- A sidebar tem um único modo de colapso (não há drawer mobile separado); o item segue o mesmo padrão dos vizinhos.
- Realtime, não lidos, edição/exclusão e anexos de DMs continuam fora do escopo (146/147).
- **[NV]**: contexts remotos, ACR, promoção e deploy de produção.

## Rollback

Revert do merge em `dev`; mudança aditiva, sem dados ou migrations.
