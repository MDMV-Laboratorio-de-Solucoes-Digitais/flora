# Evidence — 227 fiação IdP→tenant (spec 209)

- Base: `github/dev@726a3d7273`; branch `feat/227-idp-tenant-wiring`; código testado em `b7fe00de36`; data: 2026-12-12.
- Venue: contratos HTTP/DB determinísticos (mock IdP Ed25519 local, PG18 fresco `flora_227`); sem superfície visual nova (ver passo 6).

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 0 | Abertura: inventário + drenagem | 0 PRs p/ `dev`; #839 OPEN/GREEN na fila do SWE (sem babysitter necessário); preservadas `impl/*` intocadas; IDP-227a 432/3125 eleito (carga 360, races-226 128, auditoria/cursor-tupla 72); GOV vedado (último 225, teto 1/5) | PASS |
| 1 | Leg `contract::auth::db_` em PG18 fresco (`flora_227`, `--ignored --test-threads=1`) | **34 passed / 0 failed** (77s) — incl. os 3 novos: `db_oidc_callback_mapped_member_resolves_tenant_session`, `db_oidc_callback_mapped_nonmember_falls_back_to_preselection`, `db_oidc_callback_configured_claim_absent_falls_back_to_preselection` | PASS |
| 2 | `cargo test --workspace` (units, incl. `extract_idp_org_id_respects_configuration_and_claim_shape`) | **212 passed / 0 failed** (175 ignored) | PASS |
| 3 | `cargo fmt --all -- --check` + `cargo clippy --workspace --all-targets -- -D warnings` + `cargo deny check bans licenses sources` | fmt OK; clippy **RC=0**; deny ok | PASS |
| 4 | `python3 scripts/ci/check_gate_integrity.py` | `all 15 db contract floors intact (166 total)` — `auth` 31→34 nos dois arquivos do lockstep | PASS |
| 5 | `bun run check/lint/test:unit(server)/build` (apps/frontend) | svelte-check 0/0; lint limpo; unit **158 passed**; build OK | PASS |
| 6 | Capturas antes/depois | **N/A justificado**: nenhuma superfície visual muda — o callback persiste `organization_id` invisível e a consequência (pular a tela de seleção) é provada pelos contratos HTTP do passo 1. Captura browser via mock IdP registrada como oportunidade (§7a) | N/A |
| 7 | CI remoto + ACR no PR | [NV] até o PR | PENDING |

Incidentes registrados: (a) a primeira cadeia de gates abortou nos redirects (dir `/tmp/opencode/g227` inexistente) — rerodada após `mkdir`, sem afirmar resultado da rodada morta; (b) borrow `state`→`&state` no resolver (E0308) corrigido; (c) meu import de `models` no módulo tornou uma qualificação pré-existente “desnecessária” (`unused_qualifications`) — revertido o import e qualificados apenas os helpers novos, testes pré-existentes intocados; (d) `unused_results` nos seeds/inserts novos ⇒ bindings explícitos; (e) `too_many_lines` (115/100) no `callback` após o bloco de resolução ⇒ extração verbatim de `resolve_oidc_user`, sem supressões; (f) `doc_markdown` em comentários com “IdP” reescritos; (g) premissa dos artefatos SDD de piso `auth` 28 estava defasada: em HEAD (`726a3d727`) já era 31 (reconciliação via `main` no #838) — lockstep aplicado 31→34, total 166.
