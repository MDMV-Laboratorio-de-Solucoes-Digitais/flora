# Evidence — 229 IdP claim hardening (spec 211)

- Base: `github/dev@3643cb9f92`; branch `feat/229-idp-claim-hardening`; código testado em `ea00785fba`; data: 2026-12-12.
- Venue: units + contratos HTTP/DB determinísticos (mock IdP Ed25519, PG18 fresco `flora_229`); sem superfície visual nova (passo 6).

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 0 | Abertura: inventário + drenagem | #846 MERGED pelo SWE 19:07:25Z (228 em produção); 0 PRs abertos; sessão concorrente `rt004b-flip` sem heartbeat no ledger, paths disjuntos — preservada; ADV-229a 200/3125 eleito (races-226 128, SECDEF prep 96, auditoria/tupla 72; GOV vedado até o 230) | PASS |
| 1 | Leg `contract::auth::db_` em PG18 fresco (`flora_229`, `--ignored --test-threads=1`) | **34 passed / 0 failed** (80s) — contrato claim-ausente estendido verde com assert da sessão nil + fase não-mapeada (claim presente, org inexistente ⇒ fallback nil completo) | PASS |
| 2 | `cargo test --workspace` (units) | **215 passed / 0 failed** — incl. 3 units novas de `validate()` (reservados rejeitados varrendo a lista, branco rejeitado, nome comum aceito) | PASS |
| 3 | `cargo fmt --all -- --check` + `cargo clippy --workspace --all-targets -- -D warnings` + `cargo deny check bans licenses sources` | fmt OK; clippy **RC=0**; deny ok (nenhuma dependência tocada) | PASS |
| 4 | `python3 scripts/ci/check_gate_integrity.py` | `all 15 db contract floors intact (166 total)` — pisos inalterados (fase nova dentro do fn existente) | PASS |
| 5 | `bun run check/lint/test:unit(server)/build` (apps/frontend) | svelte-check 0/0; lint limpo; unit server **159 passed** (AuthState 6/6 incl. caso novo login-limpa-workspace); build OK | PASS |
| 6 | Capturas antes/depois | **N/A justificado**: nenhuma superfície visual muda (`workspaceId` stale deixa de sobreviver ao login — estado invisível, provado por unit) | N/A |
| 7 | CI remoto + ACR no PR | [NV] até o PR | PENDING |

Incidentes registrados: (a) o tmpfs `/tmp` encheu a 100% no meio da escrita dos artefatos do ciclo (2,6G de scratch de outra sessão removidos concorrentemente) — a rodada de escrita falhou sem perda (arquivos untracked intactos) e foi refeita limpa; (b) `cargo fmt` + commits excederam 300s sob contenção com a sessão concorrente `rt004b-flip` e completaram em background sem duplicação. Nenhum resultado de rodada incompleta foi citado como evidência.
