# Research — 221 bootstrap FORCE-safe

**Evidence confidence (overall): high**

Pergunta decisória: secdef (padrão 213/214) vs sequenciamento de runbook ("bootstrapar antes do flip")? Critério de parada: leitura completa dos 3 caminhos + policies `[EV-local]` — satura por construção.

## Camada por eixo (rota curta)

- Eixo único `superficie-pre-tenancy` — pergunta: o que quebra, onde, sob `flora_app`+FORCE, e qual mecanismo existente resolve? Orquestrador sequencial.

## Achados (todos `[EV-local]` 2026-12-13)

1. **Rota POST /bootstrap**: tx `pool.begin()` único (bootstrap.rs:324) com advisory lock + guard count + 6 inserts. Policies FORCE: organizations exige `id=GUC`; roles/memberships/workspaces/sessions exigem `organization_id=GUC`; users exige membership existente no GUC — **circular**: o insert do user precede o membership, logo WITH CHECK nega mesmo com GUC pré-vinculado à nova org. TenantTx simples não resolve.
2. **Status GET**: `installation_is_empty` conta organizations pelo pool; sem GUC → 0 sempre → `available=true` permanente pós-flip (sinal UX errado; o doc do handler diz nunca-autorização, mas o sinal mente).
3. **Startup overwrite**: `apply_startup_password` (config/bootstrap.rs:187) faz UPDATE users pool-direto → 0 linhas sob FORCE → `applied=false` silencioso: recovery por env deixa de funcionar pós-flip sem erro visível. O lookup por e-mail já é secdef (spec 213) mas variante sem segredo (hash NULL) — o CAS existente `flora_replace_password_hash` exige hash atual conhecido; recovery é incondicional por desenho (comentário :183).
4. **Wildcard**: seletor `*` rejeitado na validação desde 2026-11-29 (ADR-0007) — `apply_startup_password` valida antes de qualquer uso; caminhos wildcard são mortos. NC-1 respondida: **fora** (registrado, não tocado).
5. **Probe**: lista de 11 nomes em main.rs:106-116 + mensagem `/11`. Acrescentar funções exige atualizar lista+mensagem e os dois lugares de grants (migration guarded block + scripts/db/bootstrap_tenant_roles.sql). NC-2 respondida: nenhum piso de teste conta funções; a leg bootstrap (13) cobre os endpoints.
6. **Contratos existentes**: leg `contract::bootstrap::tests::db_` piso 13 — rota (4), startup (5+), status (1) — todos devem continuar verdes sem mudança de contagem.

## Users & Demand

Consumidor: instalação nova (primeira organização) e recovery de admin via env — ambos raros mas críticos; pós-flip quebrariam de forma silenciosa ou com 500, exatamente no caminho de emergência.

## Prior Art

Specs 213 (lookups secdef) e 214 (writes secdef + TenantTx create) estabeleceram o padrão: acesso pré-tenant via funções SECURITY DEFINER de `flora_secdef` (BYPASSRLS), REVOKE PUBLIC + GRANT EXECUTE flora_app, bloco guarded idempotente na migration + seção autoritativa no script de bootstrap de papéis. Este ciclo aplica o mesmo padrão aos três caminhos restantes.

## Market & Context

N/A externo — evidência toda local `[EV-local]`.

## Data & Constraints

- Atomicidade atual (lock+guard+inserts num tx) deve ser preservada: uma única função secdef transacional mantém a mesma semântica (advisory xact lock dentro da função).
- `flora_secdef` precisa INSERT nas 6 tabelas + UPDATE users (grants nas duas superfícies, migration + script).
- Senha viaja como hash já calculado (param), nunca plaintext ao SQL.

## Evidence Against the Idea

Contra: bootstrap roda uma vez por instalação; o runbook poderia mandar bootstrapar antes do flip e adiar o conserto. A favor: o overwrite de startup roda **a cada boot** enquanto as envs existirem (e o recovery é exatamente para quando algo quebra); status mentindo corrói o sinal da tela de login; e o padrão secdef já está provado — o custo é delimitado (3 funções).

## Gaps & Open Questions

- A1: ensaio sob `flora_app` real (papéis via bootstrap_tenant_roles.sql em PG descartável) prova as 3 funções sem GUC — executar no ciclo.
- NC-1 (wildcard): fora, morto por ADR-0007. NC-2 (probe): lista+mensagem atualizadas; pisos intactos.

## Sources

- `flora-api/src/routes/bootstrap.rs`, `flora-core/src/config/bootstrap.rs`, `flora-core/src/rls.rs`, migrations `20261206000500`, `20261212000001`, `20261213000001`, `scripts/db/bootstrap_tenant_roles.sql`, `flora-api/src/main.rs:88-123`, `flora-tests/src/contract/bootstrap.rs` (leitura 2026-12-13).
