# Evidence — 225 landing host-split (2026-12-14)

Roadmap: `test-roadmap.md`. Diff de código: 5 arquivos (helper+hook novos, SiteNav/SiteFooter, teste novo) + runbook. Capturas (**headless Chromium via Playwright, viewport 1280×800**; depois = build local do worktree `node build` com `--host-resolver-rules` mapeando os dois domínios p/ 127.0.0.1 — o Chromium rejeita override de `Host:` via header; antes = produção viva):

- `captures/passo1-antes-landing-qzz-prod.png` — ANTES: https://flora.mdmv.qzz.io/ serve a landing (prod viva, 200).
- `captures/passo4-depois-landing-host-publico.png` — DEPOIS: `http://flora.mdmv.com.br:4173/` serve a mesma landing (200).
- `captures/passo4-depois-login-host-interno.png` — DEPOIS: `http://flora.mdmv.qzz.io:4173/` → redirect → tela de login (URL final `/login`).

| Step | Observed | Result |
|---|---|---|
| 1 unit hostRouting | 8 testes verdes (interno prod/staging; público/apex/localhost/lookalike fora; raiz-only; loginHref absoluto só no público) | PASS |
| 2 gate frontend | `bun run check` 0 erros/0 warnings; `bun run lint` limpo (após sync de tipos + import `Handle` de `@sveltejs/kit/hooks` — Kit 3.x) | PASS |
| 3 build+preview Host | build adapter-node ok; `Host: flora.mdmv.qzz.io /` → **302 `/login`**; `Host: flora.mdmv.com.br /` → **200** landing (title ok) com 2 CTAs `href="https://flora.mdmv.qzz.io/login"` (nav+footer); localhost → 2 CTAs relativos; `/callback` e `/login?x=1` → 200 no host interno | PASS |
| 3b suíte server | 33 arquivos / 169 testes verdes (`--project server`) | PASS |
| 4 capturas | antes (prod) × depois público (landing idêntica) × depois interno (login) — conferidas visualmente | PASS |
| 5 oráculo | `gate-integrity: PASS` — 15 legs / 170 pisos intactos | PASS |

Nota: `POST /` com Host falsificado responde 403 do CSRF do próprio SvelteKit (sem Origin) — comportamento pré-existente do framework, fora do hook (que só intercepta GET); não é regressão desta spec.

## Correção pós-ACR r1 (2026-12-14, append-only)

ACR independente (contexto limpo) no head `eecfc6eb69`: **CORRECT**, sem critical/high; 2 médios + 2 lows determinísticos corrigidos em cima:
- SPA para `/` escapava do hook → guarda client-side na rota marketing; prova browser: login → "Voltar ao início" → `FINAL_URL=/login`, `SHOWS_LOGIN_WELCOME=true`, `SHOWS_LANDING_H1=false` (Chromium headless, `--host-resolver-rules`, build do worktree).
- Trailing-dot FQDN → `normalize()` + teste; provas curl: `Host: flora.mdmv.qzz.io.` `/` → 302; `Host: flora.mdmv.com.br.` → CTAs absolutos (2×).
- HEAD → hook GET+HEAD; prova: `curl -I` interno → `302 location: /login`.
- Teste do hook: `hooksServer.test.ts` 6 casos + trailing-dot no helper = 15 testes verdes nos 2 arquivos; `check` 0/0 e `lint` limpos após os fixes. Suíte completa do projeto `server` re-rodada no head final antes do push.
- Correção pós-ACR r2 (1 low): `location.assign` → `location.replace` na guarda SPA (armadilha do botão Voltar). Re-prova browser headless idêntica à da r1 (URL final `/login`, welcome visível, H1 ausente).
