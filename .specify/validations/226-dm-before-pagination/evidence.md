# Evidence — 226 paginação backward de DMs (spec 208)

- Base: `github/dev@3609a901a4`; branch `feat/226-dm-before-pagination`; código testado em `c545e5c8a3` (tip documental `0ef489c455`); data: 2026-12-12.
- Venue de captura: Playwright headless (viewport 1280×800) contra API+preview construídos deste worktree (depois) e da base `github/dev` (antes), stack local descartável (PG18 :5432, DB `flora_226cap`), servidores do próprio processo em portas verificadas (3000/4173).

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 0 | Abertura: inventário + ledger + diagnóstico read-only | 0 PRs abertos; 225 ativo intocado (spec 207); `impl/*`+`visual/154-157` preservadas; DM-226a 720/3125 (IdP→tenant 192, carga 192, SECURITY DEFINER 90) | PASS |
| 1 | Leg `contract::dms::db_` em PG18 fresco (`flora_226`) | **25 passed / 0 failed** (2 rodadas: antes e depois da refatoração de helpers do contrato) — caminhada backward 5→2, vazio no início, 422 inválido/combinado, 403 não-participante | PASS |
| 2 | `cargo fmt --all -- --check` + `cargo clippy --workspace --all-targets -- -D warnings` + `cargo deny check bans licenses sources` + `cargo test --workspace` | fmt OK (após fix de layout); clippy **RC=0** (após backtick em `UUIDv7` no doc — `doc_markdown`); deny ok; workspace **211 passed / 0 failed** (172 ignored) | PASS |
| 3 | Oráculo + guards (`check_gate_integrity.py`, deploy workflows, path policy, canaries) | `all 15 db contract floors intact (163 total)` — `dms` 24→25 em lockstep nos dois arquivos | PASS |
| 4 | `bun run check/lint/test:unit(server)/build` (apps/frontend) | svelte-check 0/0; lint limpo (após prettier de 1 linha); unit **158 passed** (32 arquivos, incl. 1 caso novo de `prependDmMessages`); build OK | PASS |
| 5 | Capturas pareadas: conversa com 55 mensagens (`histórico DM 01..55` via API), mesmo storageState, mesmos parâmetros | antes (base): página começa em DM 06, sem botão; depois (head): botão "Carregar mensagens antigas" visível; após clique: DM 01 visível e botão some. PNGs inspecionados visualmente | PASS |
| 6 | CI remoto + ACR no PR | [NV] até o PR | PENDING |

Incidentes registrados: (a) clippy local (toolchain 1.100) reprovou o doc comment novo (`UUIDv7` sem backticks) e o contrato novo (`too_many_lines` 127/100 + closure redundante) — corrigidos com backtick e extração de helpers (`list_dm_messages_page`/`dm_page_contents`/`seed_five_dm_messages`), sem supressões; (b) o binário "before" inicialmente reusou o artefato do head (target compartilhado + frescor por mtime; MD5 idêntico detectado) — rebuild forçado com `touch` nos arquivos divergentes e marcadores verificados por MD5/`grep` antes de qualquer captura; (c) seletores da captura: alvo inicial caiu no `<option>` oculto do dropdown (→ `getByRole('button', /Bob Builder/)`) e o texto da mensagem casava também no preview da lista (→ escopo `article[data-message-id]`); (d) `cargo check` local emite warnings de dependências não usadas que o toolchain 1.98.1 do CI não emite — warnings apenas, sem erros; veredito remoto é o do CI no head exato.

## Rodada ACR 1 (PR #840) — correções antes do merge

- ACR independente (subagente em contexto limpo, sem a autoavaliação do autor): **CHANGES REQUESTED** — 1 blocker determinístico (a flag `isLoadingOlder` ficaria presa quando a conversa troca ou uma mensagem é enviada durante o fetch do load-older: o token emprestado de `messageRequest` é invalidado nesses caminhos sem resetar a flag) + advisories de scroll/buffers/a11y/testes.
- Fixes aplicados: token dedicado `olderSeq` invalidado em `didLoadMessages` (com reset da flag); scroll capturado após o `await`, imediatamente antes do prepend; handlers de update/delete passam a bufferizar também durante o load-older (buffers aplicados ao prepend e limpos só no sucesso); botão com `aria-disabled`/`aria-busy` em vez de `disabled` nativo; `messageActionError` limpo no início do load-older; contrato ganha assert `field=before` no caso combinado e caso cross-org ⇒ 403.
- Advisories aceitos sem mudança (registrados no PR): cursor híbrido `id < before` vs ordenação `(created_at,id)` — espelha o `after` pré-existente e está codificado na spec 208; o fix correto é um cursor tupla `(created_at,id)` nos dois sentidos, fora do escopo deste PR. Vacuidade do `db_state()` sem envs é pré-existente e mitigada pelo CI (`run_leg` exige as duas envs).
- Re-verificação local no head corrigido: clippy `-D warnings` **RC=0**, leg `dms` **25/25**, `cargo fmt --check` OK, svelte-check 0/0, lint limpo, unit `dmMessages` 4/4, build OK.
