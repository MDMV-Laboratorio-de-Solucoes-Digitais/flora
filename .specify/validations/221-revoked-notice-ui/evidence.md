# Evidence — 221 aviso de sessões encerradas na troca de senha (spec 203)

- Base: `github/dev@ead96c25c`; branch `feat/221-revoked-notice-ui`; data: 2026-12-12.

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 0 | Abertura: `gh pr list` + `gh pr view 819` + inventário git/ledger | 0 PRs abertos; #819 MERGED pelo SWE 2026-12-12T00:44:19Z (`8c155dd39`); ledger 220 `done`+escalação; delta de INBOX = item tirateima (dono alheio/SWE Tier 4 — adendo na triagem da Autonoma, nenhuma execução); preservadas intocadas | PASS |
| 1 | `bun run check && bun run lint` | svelte-check **0 errors 0 warnings**; prettier+eslint PASS (após prefer-await no spec) | PASS |
| 2 | unit client + server | **33 passed** (+1 caso com contagem; caso sem contagem intacto) / **153 passed** | PASS |
| 3 | `bun run test:e2e -- workspace-revoked-notice` (stack local, org seed + contextos novos) | **2 passed** (setup + import); aviso "1 outra(s) sessão(ões) foi(ram) encerrada(s)…" visível; screenshot `captures/after-revoked-notice.png` conferido (antes = mensagem simples do ciclo 212) | PASS |
| 4 | `check_endpoints.py` prod na abertura | `ok=true` 7/7 na 1ª sonda | PASS |
| 5 | CI remoto + ACR no PR | [NV] até o PR | PENDING |

Incidentes registrados: (a) bootstrap do e2e levou 409 — endpoint one-shot já semeado na suíte; setup refeito provisionando na org seed com a sessão alice pós-seleção (org própria não é possível pós-seed); (b) setup seguinte falhou por pool da API antiga apontando para o DB dropado/recriado — stack reiniciado do zero resolveu; (c) eslint `prefer-await` no try/catch de navegação do spec.
- Rodada remota 1 (CI): nosso spec falhou em `GET /roles` com **429** — a janela de 100 req/min/IP estava consumida pelo seed-flow que acabara de rodar. Correção: chamadas de setup do spec com retry curto até cruzar a janela (40 tentativas × 2s; nenhum limite alterado). Reexecução local do arquivo renomeado: **2 passed** (setup + caso, 12–14s com retries engajados).
