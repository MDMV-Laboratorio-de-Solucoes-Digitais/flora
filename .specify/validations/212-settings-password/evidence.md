# Evidence — 212 troca voluntária de senha em settings (spec 194)

- Base: `github/dev@b5447a612`; branch `feat/212-settings-password`; data: 2026-12-11.

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 0 | Abertura: `gh pr list` + `gh pr view 803` + inventário git/ledger | 0 PRs abertos; #803 MERGED pelo SWE 2026-12-11T16:52:49Z (`4d138068f`); ledger 211 `done`+escalação; INBOX Autonoma sem delta; `impl/*` + `visual/154-157` preservadas intocadas | PASS |
| 1 | `bun install --frozen-lockfile && bun run check && bun run lint` | install OK (270 pacotes); svelte-check **0 errors 0 warnings**; prettier+eslint PASS | PASS |
| 2 | `bun run test:unit -- --run --project server` | **153 passed** (31 arquivos) | PASS |
| 3 | `bun run test:unit -- --run --project client` | **29 passed** (4 arquivos; +5 casos novos da seção/persistência; suíte da página forçada verde pela extração) | PASS |
| 4 | `bun run build` (VITE_API_URL=http://127.0.0.1:3000 p/ captura) | adapter-node done | PASS |
| 5 | Captura real headless `capture.mjs` (Chromium headless, 1280×800, API+preview locais, DB fresco `flora_212_shot`) | `CAPTURE PASS`: bootstrap 201 → provisiona sinalizado → login UI forçada → org auto-selecionada `/tasks` → `/settings` seção Senha visível → troca voluntária → "Senha alterada com sucesso." sem sair da página; relogin final 200 sem flag; senha anterior 401. PNGs `/tmp/opencode/212-shots/212-settings.png` (74K) e `212-settings-after.png` (73K) conferidos visualmente | PASS |
| 6 | `python3 scripts/ci/check_gate_integrity.py` | `ok all 15 db contract floors intact (161 total)` | PASS |
| 7 | `check_endpoints.py` prod na abertura | `ok=true` 7/7 na 1ª sonda | PASS |
| 8 | CI remoto + ACR no PR | [NV] até o PR | PENDING |

Incidentes registrados: (a) eslint pegou nome booleano `changed` sem prefixo → `hasChanged`; (b) 1ª rodada client falhou 1 caso: `getByText('Senha')` casa 6 elementos por substring (strict mode violation) → locators por `getByRole('heading', {exact:true})`; reexecução 29/29. (c) 1ª captura falhou no clique "Selecionar": a página auto-seleciona a única org e navega a `/tasks` antes — script ajustado para esperar `/tasks` com fallback de clique; DB recriado e captura verde na 2ª rodada.
