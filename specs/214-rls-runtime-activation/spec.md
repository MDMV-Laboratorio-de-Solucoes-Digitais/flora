# Spec 214 — RLS runtime activation (ADR-0006 step 2, code half)

## Objetivo
Separar as migrações de startup do pool da aplicação para que o runtime possa conectar como `flora_app` (`NOBYPASSRLS`) sob FORCE RLS, com gate de prontidão fail-closed — sem mudar o comportamento default (pool superuser).

## Requisitos
- FR-001: `DatabaseConfig` ganha `migration_url: Option<String>` (env `FLORA_DATABASE__MIGRATION_URL` via figment; default `None`). Valor presente e vazio é erro de validação explícito.
- FR-002: Com `migration_url` setado, o startup roda `run_migrations` num pool dedicado construído dessa URL (mesmas opções de pool) e o fecha ao terminar; nunca usa esse pool para tráfego.
- FR-003: Sem `migration_url`, o comportamento é o atual: migrações pelo pool da aplicação — e um pool não-bypass nesse modo falha no startup com mensagem acionável (nunca boot parcial silencioso).
- FR-004: Pool não-bypass só sobe após prova de catálogo: exatamente as 7 funções `flora_lookup_*` conhecidas existem em `public` com owner `flora_secdef`; qualquer divergência ⇒ fail closed nomeando a causa. Pool bypass ⇒ warn de modo legado e segue (default Seed inalterado).
- FR-005: Nenhuma mudança de schema, policies, grants ou comportamento de request handler; nenhum dependência nova (`cargo deny` intacto).
- FR-006: Documentação operacional no cabeçalho de `scripts/db/bootstrap_tenant_roles.sql` (procedimento de ativação + rollback) e bullet de tenant no `AGENTS.md` atualizados para a realidade opt-in.
- FR-007: Ensaio executado em PostgreSQL 18 descartável: DB fresco sobe pelo pool superuser (migrações + bootstrap one-shot) → aplica o script de bootstrap → reinicia como `flora_app` + `migration_url` superuser → fluxos autenticados passam (password-login via secdef, select-organization, tasks); caso negativo (`flora_app` sem `migration_url` em DB fresco) falha fechado no startup. Evidência em `.specify/validations/214-rls-runtime-activation/evidence.md`.

- FR-008 (adendo pós-ensaio): as escritas de sessão executáveis pelo pool funcionam sob FORCE RLS sem GUC de tenant — `create()` insere dentro de `TenantTx` vinculada à org da sessão (GUC nil explícito para sessões pré-seleção, que só enxerga linhas nil-org) e as revogações (`revoke`, `revoke_all_for_user_except_jti`) executam via funções `SECURITY DEFINER` dedicadas (migration nova `20261213*`, grants no bootstrap). O ensaio FR-007 provou a necessidade: password-login falhava com `violates row-level security policy for table "sessions"` sob `flora_app`.
- FR-009 (adendo): o probe de prontidão do startup passa a exigir exatamente **11** funções (7 lookups da spec 213 + 2 de revogação + 2 de password-change, FR-010) owned por `flora_secdef`; o contrato DB ganha o leg `db_secdef_session_writes_without_guc` (piso `tenant_isolation` 10→11).
- FR-010 (adendo 2, pós-reensaio): o caminho de password-change também não pode tocar `users` pelo pool direto — lookup por id (com hash, só para esse caminho) e o CAS de troca de hash passam pelas novas funções definer `flora_lookup_user_by_id_for_password_auth` / `flora_replace_password_hash` (migration `20261213*` + grants no bootstrap, incluindo `UPDATE ON users` ao `flora_secdef`); `revoke_by_jti` passa a compor lookup secdef + revoke-by-id. O reensaio provou a necessidade: `POST /auth/change-password` retornava 401 sob `flora_app` porque `find_by_id` em `users` via zero linhas sem GUC.

## Critérios de aceite
- Gates locais: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `check_gate_integrity.py` PASS com pisos inalterados (15 legs/167).
- Ensaio FR-007 verde nos dois cenários (positivo e negativo) com saída colada na evidência.
- Nenhum required check/workflow/config de CI tocado.

## Não-objetivos
Flip operacional em staging/produção (ato do SWE, B2); novas funções secdef; rewiring de escritas; mudança nas policies; promoção automática de qualquer ambiente.
