# Evidence — 210 UI de troca forçada de senha (spec 192)

- Base: `github/dev@7b13fa0a4`; branch `feat/210-forced-password-ui`; data: 2026-12-11.

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 0 | Abertura: `gh pr list` + `gh pr view 797` + inventário git/ledger | 0 PRs abertos; #797 MERGED pelo SWE 2026-12-11T14:23:52Z (`eed74650a`, tree `d1788726e` == dev); ledger 209 `done`+escalação; `impl/*` preservadas intocadas; `visual/154-157` = 1 commit só de PNGs docs/visual, sem worktree → preservada desconhecida, intocada | PASS |
| 0b | `check_endpoints.py` prod (retry após timeout web transitório na 1ª tentativa) | `ok=true`, 7/7 probes 200 [EV]; staging: web 200 nos hosts presumidos, host de API presumido não resolve → `[NV]` (não afirmado fora do ar) | PASS/[NV] |
| 1 | `bun install --frozen-lockfile && bun run check && bun run lint` | install OK (270 pacotes); svelte-check **0 errors 0 warnings**; prettier+eslint PASS | PASS |
| 2 | `bun run test:unit -- --run --project server` | **153 passed** (31 arquivos) | PASS |
| 3 | `bun run test:unit -- --run --project client` | **24 passed** (3 arquivos; +9 casos novos: 1 login sinalizado, 8 página/persistência) | PASS |
| 4 | `bun run build` (VITE_API_URL=http://127.0.0.1:3000 p/ captura) | adapter-node done | PASS |
| 5 | Captura real headless `capture.mjs` (Chromium headless, viewport 1280×800, API+preview locais, DB fresco `flora_210_shot`) | `CAPTURE PASS`: bootstrap 201 → provision 201 → login UI pousou em `/change-password` → troca → `/select-org`; relogin nova 200 sem flag; senha inicial 401. PNGs: `/tmp/opencode/210-shots/210-change-password.png` (28,9K) e `210-after.png` (53,4K), conferidos visualmente | PASS |
| 6 | `python3 scripts/ci/check_gate_integrity.py` | `ok all 15 db contract floors intact (160 total)` | PASS |
| 7 | CI remoto + ACR no PR | [NV] até o PR | PENDING |

Incidentes de implementação registrados: (a) 1ª rodada falhou o leg auth do ciclo anterior por bind fora de ordem — neste ciclo, svelte-check pegou falta de `getByLabel`/`locator` no BrowserPage do Vitest (substituídos por placeholders distintos) e o eslint pegou nome booleano sem prefixo (`mustChangePassword` → `hasPendingPasswordChange`), ternário aninhado no goto do login e `getElementById` — tudo corrigido antes dos verdes acima; (b) boot local da API exige `FLORA_APP__CORS_ORIGINS` como array JSON (`["http://127.0.0.1:4173"]`), string simples é rejeitada pelo Figment — registrado p/ reprodução da captura.
