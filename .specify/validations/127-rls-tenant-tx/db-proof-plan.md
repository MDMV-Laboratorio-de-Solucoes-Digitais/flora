# Plano de prova DB — ciclo 127 wrapper de transação tenant

**Data**: 2026-11-29 · **Base**: `github/dev@dbf4d34b9b` · **Autoridade**: ADR-0005 (RLS fail-closed), ADR-0006 (rollout em duas etapas), canário 067 (`docs/research/2026-11-18-067-c6-canary-rls-design.md`)

> **NADA É APLICADO EM RUNTIME.** Todo o SQL abaixo é **referência para prova em PostgreSQL 18 descartável** (porta livre, database `flora_rls_proof`, snapshot prévio). Nenhuma policy, `FORCE`, role, credencial, migration, required check ou deploy é alterado em ambiente real. A promoção exige autorização explícita do SE (ADR-0006 §3). Saídas reais ficam `PENDENTE` em `evidence.md`.

## 1. Ambiente e premissas

- PG18 descartável em `127.0.0.1:<PORTA_LIVRE>` (ex.: `15434`), com as migrations de `flora-core/src/migrations/sql/` aplicadas; sem dado de produção. Exportar `FLORA_DATABASE__POSTGRES_URL` e `DATABASE_URL` apontando para o mesmo DB.
- Aprovisionar papéis e policies **como superuser da instância descartável**, nunca com a role da app em produção.
- O GUC vem **apenas** de `AuthExtractor::require_org()` (sessão verificada), nunca de `X-Organization-ID`; `set_config(..., true)` é a primeira instrução de um `BEGIN` explícito e é reafirmado antes do `COMMIT`. Para queries diretas de prova (psql), o valor é um UUID de org semeada no DB descartável, substituído no comando abaixo — nenhuma credencial ou segredo é registrado.
- Este SQL é a Fase 1–3 do canário 067: **9 tabelas operacionais**, não as 11 do desenho histórico do ADR-0005. `organizations`/`users` ficam fora do canário operacional porque login e lookup por `jti` ocorrem antes do GUC (§4, item 5 do canário).

## 2. Papéis (separação ADR-0004)

```sql
-- Executar somente no DB DESCARTÁVEL; NÃO em runtime/produção.
CREATE ROLE flora_owner NOLOGIN NOBYPASSRLS;  -- dono do schema, usado para DDL
CREATE ROLE flora_app   LOGIN   NOBYPASSRLS;  -- role de conexão da aplicação

ALTER SCHEMA public OWNER TO flora_owner;
ALTER TABLE channels, files, memberships, messages, notifications,
            roles, sessions, tasks, workspaces
    OWNER TO flora_owner;

GRANT USAGE ON SCHEMA public TO flora_app;
GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA public TO flora_app;
GRANT USAGE, SELECT ON ALL SEQUENCES IN SCHEMA public TO flora_app;

SELECT rolname, rolcanlogin, rolbypassrls
  FROM pg_roles WHERE rolname IN ('flora_owner', 'flora_app');
-- esperado: flora_owner = f/f ; flora_app = t/f
```

Nenhuma das duas roles tem `BYPASSRLS`. Backup/restore com `row_security = off` e role dedicada é tratado como **[NV]** na Fase 4, fora deste plano; nenhuma credencial é copiada para artefato.

## 3. Contrato do GUC e fail-closed

- Leitura: `current_setting('app.current_organization_id', true)` (o segundo argumento `true` evita erro quando ausente).
- Expressão: `NULLIF(current_setting('app.current_organization_id', true), '')::uuid`.
- GUC **ausente ou vazio** ⇒ `NULL` ⇒ nenhuma linha: fail-closed por zero linhas.
- GUC **não-vazio e inválido** ⇒ erro de cast `invalid input syntax for type uuid`: fail-closed por erro, **não** por zero linhas (distinção registrada no canário 067 §6).
- Proibidos: `OR true`, fallback permissivo, `SET`, `set_config(..., false)` (vazaria no pool), leitura de header não verificado e qualquer role com `BYPASSRLS`.

## 4. Policies RESTRICTIVE + FORCE (referência, não aplicada)

Forma canônica para cada uma das 9 tabelas com `organization_id` direto — `channels`, `files`, `memberships`, `messages`, `notifications`, `roles`, `sessions`, `tasks`, `workspaces`:

```sql
CREATE POLICY flora_tenant_isolation ON tasks
    AS RESTRICTIVE FOR ALL TO flora_app
    USING (organization_id = NULLIF(current_setting('app.current_organization_id', true), '')::uuid)
    WITH CHECK (organization_id = NULLIF(current_setting('app.current_organization_id', true), '')::uuid);
ALTER TABLE tasks FORCE ROW LEVEL SECURITY;
```

Aplicação do mesmo formato às nove tabelas (DB descartável):

```sql
DO $rls$
DECLARE
    t   text;
    guc text := $$NULLIF(current_setting('app.current_organization_id', true), '')::uuid$$;
BEGIN
    FOREACH t IN ARRAY ARRAY[
        'channels', 'files', 'memberships', 'messages', 'notifications',
        'roles', 'sessions', 'tasks', 'workspaces'
    ] LOOP
        EXECUTE format($ddl$
            CREATE POLICY flora_tenant_isolation ON %I
                AS RESTRICTIVE FOR ALL TO flora_app
                USING (organization_id = %s)
                WITH CHECK (organization_id = %s);
            ALTER TABLE %I FORCE ROW LEVEL SECURITY;
        $ddl$, t, guc, guc, t);
    END LOOP;
END
$rls$;
```

`WITH CHECK` impede escrever linha em outra org; `AS RESTRICTIVE` impede que uma policy permissiva acidental abra o escopo; `FORCE` faz o dono também respeitar RLS. Formas **fora do canário operacional**, registradas apenas como referência do ADR-0005: `organizations` usaria `id = GUC` e `users` usaria `EXISTS (SELECT 1 FROM memberships m WHERE m.user_id = users.id AND m.organization_id = GUC)`; incluí-las exige `SECURITY DEFINER` com `search_path` fixo e autorização do SE, porque autenticação/lookup por `jti` precedem o GUC.
**Nota (2026-11-30; ver §9):** a forma apenas `AS RESTRICTIVE` acima filtra, mas não concede acesso; a prova em PG18 descartável exigiu também uma policy `AS PERMISSIVE` com a **mesma expressão GUC**, preservando o AND fail-closed. O texto histórico desta seção permanece como desenho original.

## 5. Verificação esperada (preencher em `evidence.md`)

Execute como `flora_app`, uma transação por cenário; os comandos abaixo são o desenho da prova, não saídas obtidas:

```sql
-- (i) GUC ativo: linhas da org A são visíveis
BEGIN;
SELECT set_config('app.current_organization_id', '<UUID_ORG_A>', true);
SELECT count(*) FROM tasks;                    -- esperado: > 0
COMMIT;

-- (ii) GUC ausente: fail-closed
BEGIN;
SELECT count(*) FROM tasks;                    -- esperado: 0
COMMIT;

-- (iii) cross-org: org B não vê tarefa da org A
BEGIN;
SELECT set_config('app.current_organization_id', '<UUID_ORG_B>', true);
SELECT count(*) FROM tasks WHERE id = '<UUID_TAREFA_ORG_A>';  -- esperado: 0
COMMIT;
```

Regra de parada: qualquer linha cross-tenant, qualquer GUC vazando após `COMMIT` ou qualquer required check `skipped` interrompe a prova e dispara o rollback (§7). Os filtros `WHERE organization_id = ?` da app permanecem ativos em todos os cenários — a prova SQL é direta, sem intermediary da app.

## 6. Mutation test (provar que a policy filtra, não o teste)

Objetivo: demonstrar que a suíte não é vácua. Fazer **somente no DB descartável**, com queries diretas como `flora_app` (sem filtros da app):

```sql
-- Mutação: remover a RESTRICTIVE de tasks e inserir permissiva explícita
DROP POLICY flora_tenant_isolation ON tasks;
CREATE POLICY flora_tmp_permissive ON tasks
    AS PERMISSIVE FOR ALL TO flora_app USING (true) WITH CHECK (true);

-- Repetir (iii): a consulta cross-org agora RETORNA a linha ⇒ teste cross-org FALHA.
-- Isso prova que era a policy RESTRICTIVE quem filtrava.

-- Restaurar e repetir (i)-(iii): cross-org volta a 0 linhas
DROP POLICY flora_tmp_permissive ON tasks;
CREATE POLICY flora_tenant_isolation ON tasks
    AS RESTRICTIVE FOR ALL TO flora_app
    USING (organization_id = NULLIF(current_setting('app.current_organization_id', true), '')::uuid)
    WITH CHECK (organization_id = NULLIF(current_setting('app.current_organization_id', true), '')::uuid);
ALTER TABLE tasks FORCE ROW LEVEL SECURITY;
```

Observação técnica: se a policy for apenas removida (sem a permissiva temporária), o padrão do PostgreSQL com RLS ativo e nenhuma policy aplicável é negar — ambas as contagens viram 0, e a asserção **positiva** (i) falha, não a (iii). O teste deve falhar em pelo menos uma das asserções; a mutação com policy permissiva é a que faz explicitamente o teste cross-org falhar. Nenhuma dessas alterações é aplicada em runtime.

## 7. Rollback (sem dado destrutivo)

1. Parar a carga da prova e registrar o motivo (linha cross-org, latência, erro de GUC etc.).
2. `ALTER TABLE <tabela> NO FORCE ROW LEVEL SECURITY;` nas tabelas do canário.
3. `DROP POLICY flora_tenant_isolation ON <tabela>;` (e `DROP POLICY flora_tmp_permissive ...` se criada).
4. **Manter** os filtros `WHERE organization_id = ?` da aplicação — eles nunca saíram e continuam sendo a fronteira primária (ADR-0005).
5. Se criados no DB descartável, remover os papéis `flora_app`/`flora_owner` e seus grants; manter o wrapper de transação (inofensivo sem policies) ou revertê-lo em commit separado, sem `git push --force` (**NO FORCE**).
6. Repetir (i)–(iii) e confirmar contagens idênticas ao baseline pré-prova; anexar saídas a `evidence.md`. Snapshot é evidência, não é restaurado cegamente.
7. Nenhuma `DELETE`, `UPDATE` ou `TRUNCATE` faz parte do rollback.
**Nota (2026-11-30; ver §9):** `NO FORCE` do passo 2 não desliga `ENABLE ROW LEVEL SECURITY`; para recuperar o baseline o rollback exige `ALTER TABLE <tabela> DISABLE ROW LEVEL SECURITY` após `NO FORCE`, além do `DROP POLICY` das policies. O texto histórico desta seção permanece como desenho original.

## 8. Estado / [NV]

- **[NV]** execução de qualquer SQL acima; nenhum resultado está colado em `evidence.md`.
- **[NV]** Fases 2–4 do canário (latência/plano, promoção, round-trip de backup), required checks remotos e estado de RLS em produção.
- **Nada aplicado em runtime**: este documento é desenho de prova em DB descartável e não autoriza deploy, credenciais, mudança de gate ou promoção de RLS (ADR-0006 §3).

## 9. Correções executadas — 2026-11-30T01:55Z (append-only, DB descartável)

1. **Policy permissiva é necessária.** A forma do §4 com apenas `AS RESTRICTIVE` retornou **0 linhas mesmo com GUC válido** no PG18 descartável: policies restritivas filtram, mas não concedem acesso. A prova passou após criar, nas mesmas nove tabelas, `CREATE POLICY flora_tenant_allow ... AS PERMISSIVE FOR ALL TO flora_app USING (organization_id = <GUC>) WITH CHECK (<mesma expressão>)`. Como ambas usam a mesma expressão, a combinação AND preserva fail-closed: GUC válido → 1, sem GUC → 0, cross-org → 0.
2. **Rollback exige `DISABLE`.** `ALTER TABLE ... NO FORCE ROW LEVEL SECURITY` não desliga `ENABLE`; com zero policies o default-deny continuou retornando 0. O baseline de 2 linhas só foi recuperado após `ALTER TABLE tasks DISABLE ROW LEVEL SECURITY` e `DROP POLICY` das duas policies. Atualize o §7: passo 2 deve ser `NO FORCE` **seguido de** `DISABLE ROW LEVEL SECURITY` nas tabelas do canário.
3. **Sintaxe PostgreSQL.** `ALTER TABLE a, b, ...` não existe; use laço `DO` com `EXECUTE format('ALTER TABLE %I ...', t)` para owner/FORCE/policies — foi a causa do primeiro erro de execução.

Todas as correções acima foram aplicadas **somente no container descartável** `flora-rls-proof-20261130` (porta 15437). Nada foi aplicado em runtime, staging ou produção; a promoção da Fase 4 continua sob autorização do SWE (ADR-0006 §3).
