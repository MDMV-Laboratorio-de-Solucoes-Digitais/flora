# Evidence — 231 SECURITY DEFINER prep (spec 213)

- Base: `github/dev@98f642b56b`; branch `feat/231-secdef-prep`; data: 2026-12-12.
- Venue: contratos DB determinísticos em PostgreSQL 18 fresco (`flora_231`, migrations aplicadas do zero via `run_migrations`); nenhuma mudança de pool/credencial executada (flip segue Tier-4).

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 0 | Abertura: inventário + drenagem | #850 MERGED pelo SWE 20:25:02Z (229 em produção); 0 PRs abertos; SECDEF-231a 96/3125 eleito (auditoria/tupla 72; GOV sem candidato que passe o filtro) | PASS |
| 1 | Leg `contract::tenant_isolation::db::db_` em PG18 fresco | **10 passed / 0 failed** — incl. `db_secdef_lookups_without_guc`: sob `SET LOCAL ROLE` sem GUC, SELECTs diretos = 0 linhas (controle negativo), as 7 funções resolvem as linhas semeadas, chaves erradas vazias, owner = `flora_secdef`, role sem grant negado | PASS |
| 2 | Leg `contract::auth::db_` em PG18 fresco | **34 passed / 0 failed** (102s) — regressão zero dos callers religados (callback OIDC, password-login via método dedicado, refresh, select-org, logout) | PASS |
| 3 | `cargo fmt --all -- --check` + `cargo clippy --workspace --all-targets -- -D warnings` + `cargo test --workspace` | fmt OK; clippy **RC=0**; workspace test RC=0 (215 passed na rodada pré-grants; grants posteriores são só literais SQL + migration, revalidados pelas legs do passo 1–2 no mesmo head de código) | PASS |
| 4 | `python3 scripts/ci/check_gate_integrity.py` | PASS (**167 total**; `tenant_isolation` 9→10 nos dois arquivos do lockstep) | PASS |
| 5 | Capturas antes/depois | **N/A justificado**: backend-only (migration + SQL); nenhuma superfície de usuário muda — a prova comportamental é o contrato do passo 1 | N/A |
| 6 | CI remoto + ACR no PR | [NV] até o PR | PENDING |

Incidentes registrados (nenhuma rodada abortada citada como evidência):
(a) a primeira aplicação da migration falhou — `SETOF sessions` exige a ordem física das colunas e `id_token_hint` (adicionado por ALTER posterior) não é a 6ª coluna; corrigido com `SELECT *` nas 5 funções `SETOF` e validado por aplicação manual em psql antes das legs;
(b) com o ownership transferido ao `flora_secdef`, as chamadas definer falharam com permission denied nas tabelas base (privilégios de tabela são checados contra o owner da função) — corrigido com `GRANT SELECT` ao definer nos três lugares (bloco guardado da migration, seção do bootstrap, setup do contrato) e legs rerodadas do zero em DB fresco;
(c) a primeira rodada da leg de tenant usou filtro sem o segmento `db::` duplicado do `rust.yml` (zero-match com exit 0 — a vacuidade clássica dos pisos); rerodada com o filtro exato do workflow, 10/10.

## Rodada ACR 1 (PR #854) — correções antes do merge

- ACR independente (subagente em contexto limpo): **CHANGES REQUESTED** — 1 blocker de segurança determinístico: `SET search_path = public, pg_catalog` sem `pg_temp` lista faz o PostgreSQL buscar `pg_temp` **primeiro** para relações; qualquer caller com execução SQL como `flora_app` pode criar temp tables sombreadoras (`sessions`/`users`) e lê-las sob privilégios BYPASSRLS do definer.
- Fixes aplicados: `search_path = pg_catalog, public, pg_temp` (pg_temp explicitamente por último) nas 7 funções + tabelas schema-qualificadas (`public.…`) + listas explícitas na ordem física das tabelas (substituindo o `SELECT *` da rodada anterior — colunas futuras quebram o próximo `CREATE OR REPLACE` ruidosamente em vez de alargar a superfície); loop de grants/ownership escopado por lista exata das 7 funções (não mais `LIKE`); `NOTICE` → `WARNING` no bloco guardado; contrato reestruturado para provar o caminho real — cria o role definer **antes** da migration (pool cru), assevera por contagem no catálogo que as 7 funções ficaram owned pelo definer pela via da migration, adiciona controle direto de `memberships` e negação também na função de password-auth.
- Advisories aceitas: exposição do hash a qualquer contexto SQL de `flora_app` via função de password-auth (aceitável sob a confiança do pool compartilhado — é o role que pós-flip lê as tabelas sob policy); `LIKE`→lista exata também no setup do contrato.
- Re-verificação local no head corrigido: clippy RC=0, workspace test RC=0, oráculo PASS (167), legs `tenant_isolation` **10/10** e `auth` **34/34** em DB fresco (migration reaplicada do zero via `run_migrations`).

## Rodada CI remota 1 (PR #854, head pré-ACR 6fff5909b5)

- `[EV]` Checks do head antigo: `rust-build` SUCCESS, `db-tests` **FAILURE** — único teste vermelho: `contract::bootstrap::tests::db_startup_password_overwrites_existing_hash` ("startup password was not applied"); as demais 14 legs verdes na mesma rodada (inclusive tenant_isolation 10/10 e auth 34/34).
- Causa determinística: o contrato lia o hash gravado via `repo.find_by_email(email).and_then(|u| u.password_hash)` (4 sites); pela spec 213 esse método passou à variante sem segredo (`password_hash` sempre NULL), logo o assert falhava mesmo com a escrita íntegra. Auditoria de callers: produção usa só `id`/`oidc_subject` de `find_by_email`/`find_by_oidc_subject` (`resolve_oidc_user`, `apply_startup_password`); único consumidor do hash era o próprio teste.
- Fix: os 4 sites do contrato passam a usar `find_for_password_auth_by_email` (semântica correta: verificar credencial gravada). A leg `bootstrap` (13) — não rodada no roadmap local inicial, lacuna registrada — entrou na cadeia de re-verificação local junto das legs tenant/auth.

## Re-verificação local pós-rodada ACR 1 + fix CI (head de código 434982ce07)

- `[EV]` Em PostgreSQL 18 fresco (`flora_231` recriado): clippy RC=0, `cargo test --workspace` RC=0, oráculo PASS (167), leg `tenant_isolation` **10/10**, leg `auth` **34/34** (203s), leg `bootstrap` **13/13** (150s) — esta última cobre o contrato que falhou remotamente, agora lendo o hash via `find_for_password_auth_by_email`.

## Rodada ACR 2 (PR #854) — blocker de ordem CI + fixes

- ACR independente: **CHANGES REQUESTED** — blocker `pg_temp` da rodada 1 **confirmado fechado** nas 7 funções; novo blocker determinístico de ordenação: na CI as legs compartilham um DB e `auth` roda antes de `tenant_isolation`, logo a migration aplicava sem o role `flora_secdef` existir, o bloco guardado one-shot pulava a transferência e o assert `owned == 7` falhava (`owned == 0`) quando a leg de tenant finalmente criava o role — execuções locais de leg única mascaravam.
- Fixes: (1) a migration passa a **criar o role oportunisticamente** no bloco guardado (`CREATE ROLE` em sub-bloco com `WARNING` em `insufficient_privilege`, nunca derruba o deploy; bootstrap segue autoritativo e convergente) — provado por apply manual transacional em DB fresco sem o role: role criado `BYPASSRLS`, **7 owned**; (2) contrato normaliza os atributos do role (`ALTER ROLE`) e **deixa de re-conceder** o `SELECT` de tabelas no setup (a assertiva volta a provar o grant da migration/bootstrap, não o do próprio teste); (3) grants de tabela schema-qualificados (`public.…`) na migration e no bootstrap.
- `[EV]` Re-verificação local na **ordem da CI** (head de código `21fdf8f034`, mesmo DB fresco `flora_231`): fmt OK, clippy RC=0, workspace test RC=0, oráculo PASS (167), leg `auth` **34/34** → leg `tenant_isolation` **10/10** → leg `bootstrap` **13/13**. A ordenação auth→tenant reproduz a sequência do job `db-tests` e prova que o assert de ownership não depende mais de qual leg aplica a migration primeiro.
