# Shape — 221 bootstrap FORCE-safe

## Option 1 — Runbook: bootstrapar antes do flip, código intocado
Appetite: `small` (zero código). Instalação nova pós-flip nasce quebrada; recovery por env vira no-op silencioso a cada boot; status mente. O flip vira armadilha operacional permanente. Rejeitada.

## Option 2 — Três funções secdef no padrão 213/214 (recommended)
Nova migration com: (a) `flora_bootstrap_first_tenant(...)` — advisory lock com a mesma chave, guard de contagem, os 6 inserts na ordem FK atual, retorno `(created, org_id, user_id, workspace_id)`; (b) `flora_count_non_system_organizations()` — para o status; (c) `flora_replace_password_hash_unconditional(user_id, new_hash, updated_at)` — recovery do startup (a variante CAS existente exige o hash atual, que o lookup sem-segredo não tem). Handler chama (a) e mapeia `created=false→409`; status chama (b); startup chama (c). Probe 11→14; grants INSERT (6 tabelas) + nomes nas duas superfícies. Appetite: `medium` (budget delimitado pelo padrão existente).
- Trade-offs: superfície secdef cresce (14 funções vigiadas pelo probe); parâmetros largos na função de bootstrap (mitigado por payload único tipado no handler).
- Rabbit holes: ordem dos grants em ambientes já flipados (migration roda como owner privilegiado na migração de pool — mesmo caminho das specs 213/214).
- O que derruba: ensaio sob `flora_app` falhar por grant/owner — aí o desenho volta com grants corrigidos antes de qualquer merge (fail-closed do probe).

**Recommended option:** Option 2 — as três superfícies pré-tenant atrás de SECURITY DEFINER, atomicidade e respostas HTTP inalteradas.

## Option 3 — TenantTx multi-fase com GUC trocado no meio do tx
Um tx, GUC pré-vinculado à nova org via helper novo no rls.rs, contador via secdef, inserts em ordem FK — mas o insert de `users` continua negado pelo WITH CHECK de membership (circularidade provada no research). Só funcionaria com membership pré-inserida sem FK ao user — impossível. Rejeitada por inviabilidade provada.

## Fora do shape (Out of scope da recomendada)
Wildcard expirado e seus caminhos; janitor/touch; outros repositórios pool-direct fora da superfície de instalação; executar o flip; qualquer mudança de contrato HTTP.

## Assumptions to Validate
- A1: o ensaio sob `flora_app` (papéis do script autoritativo em PG descartável) cria a instalação, rejeita a segunda e substitui a senha — sem GUC.
- A2: a leg bootstrap existente (13) continua verde sem alteração de contagem nas duas pontas (bypass local + ensaio).
