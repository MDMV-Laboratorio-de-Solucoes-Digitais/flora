# Evidence - 144: Título por rota e mailto com destinatário

- **Data**: 2026-12-02 · **Ambiente**: worktree `144-route-titles` sobre `github/dev` (`b0630e387b`), preview `127.0.0.1:4173`, sonda Playwright sem API (SSR + navegação client-side + axe).
- **Script**: `/tmp/titles-probe.mjs` (execução real em Chromium).
- **Captura**: `.specify/validations/144-route-titles/captures/landing-title.png`.

| Passo | Ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `bun run check` | `4919 FILES 0 ERRORS 0 WARNINGS` | PASS |
| 2 | `bunx eslint` (rotas, landing, e2e) | sem achados | PASS |
| 3 | `bun run test:unit -- --run --project server` | `117 passed` | PASS |
| 4 | `bun run build` | `✔ done` | PASS |
| 5 | SSR de 12 rotas: exatamente um `<title>` | 12/12 com um único título | PASS |
| 6 | SSR: título esperado por rota | `/`, `/login`, `/callback`, `/select-org`, `/channels`, `/tasks`, `/files`, `/notifications`, `/settings`, `/dms`, `/demo`, `/demo/playwright` corretos | PASS |
| 7 | Client: `/login` -> "Voltar ao início" (SPA) -> `/` | `document.title` = título da landing; um único `<title>` | PASS |
| 8 | `mailto:` na landing | 4 links, todos com `contato@mdmv.com.br` | PASS |
| 9 | Full load `/tasks` | `document.title` = "Tarefas · Flora" | PASS |
| 10 | axe WCAG 2.2 AA em `/tasks` | sem achados | PASS |

Resultado: **30/30 checks passed** (`PROBE_RC=0`).

## Limitações

- A sonda não sobe API/Postgres: títulos são SSR/markup e não dependem de dados; a navegação autenticada entre rotas é coberta pelo smoke `seed-flow` no CI (`e2e-browser`, advisory).
- CI/PR/promoção remotos: `[NV]` até observação ao vivo.
