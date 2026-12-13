# Spec 221 — bootstrap FORCE-safe via SECURITY DEFINER

Assessment: `.specify/assessments/221-bootstrap-force-safety/` (decision `Verdict: go`, Option 2; inviabilidade do TenantTx provada por circularidade user↔membership nas policies).

## Objetivo
Tornar a superfície pré-tenant de instalação/recovery executável sob o pool `flora_app` com FORCE RLS — sem GUC — mantendo atomicidade, respostas HTTP e semântica de recovery idênticas às atuais (pool bypass).

## Requisitos
- FR-001: migration nova `20261213000002_security_definer_bootstrap.sql` com 3 funções SECURITY DEFINER no padrão 213/214 (`SET search_path = pg_catalog, public, pg_temp`, REVOKE ALL FROM PUBLIC, bloco guarded de ownership/grants):
  - `flora_count_non_system_organizations() RETURNS bigint` (STABLE): conta organizações com `id <> '00000000-0000-0000-0000-000000000000'`.
  - `flora_replace_password_hash_unconditional(p_user_id uuid, p_new_hash text, p_updated_at timestamptz) RETURNS boolean`: UPDATE users por id (sem tocar `must_change_password`, paridade com o UPDATE atual), retorna se a linha existiu.
  - `flora_bootstrap_first_tenant(...)` (plpgsql): `pg_advisory_xact_lock(p_lock_key)` com a mesma chave do handler; se já existe organização não-sistema retorna `(created=false, null, null, null)` sem escrever; senão insere org→user→role→membership→workspace→session (timestamps = `p_now` incondicional de sessão; `password_updated_at=p_now`; `idp_org_id NULL`; `refresh_token_id NULL`) e retorna `(true, org_id, user_id, workspace_id)`. Parâmetros tipados explícitos para cada campo hoje bindado pelo handler; senha chega só como hash.
- FR-002: handler `POST /bootstrap` mantém validação/hash/modelos/resposta; substitui tx+inserts por uma única chamada à função de FR-001; `created=false` → `Error::DuplicateEntry("bootstrap already completed")` (409 como hoje); deletes de `insert_tenant`/`insert_session` mortos.
- FR-003: `installation_is_empty` passa a chamar `flora_count_non_system_organizations` (status GET e qualquer uso restante); semântica idêntica.
- FR-004: `apply_startup_password` (config/bootstrap.rs) substitui o UPDATE pool-direto por `flora_replace_password_hash_unconditional`; retorno `applied` preservado. Caminhos wildcard expirados intocados (rejeitados na validação antes de qualquer uso — ADR-0007).
- FR-005: probe de startup (`main.rs`) passa a exigir **14** funções (11 atuais + 3 novas) com mensagem `/14`; `scripts/db/bootstrap_tenant_roles.sql` ganha os 3 nomes no bloco autoritativo + `GRANT INSERT` a `flora_secdef` nas 6 tabelas (e SELECT em organizations já existente); bloco guarded da migration concede os mesmos grants quando o papel existe.
- FR-006: nenhum contrato HTTP muda; pisos inalterados (leg bootstrap 13, oráculo 170); nenhuma outra tabela/repositório tocado.

## Critérios de aceite
- Ensaio executado em PG18 descartável com papéis reais do script autoritativo: como `flora_app` sem GUC — count=0; bootstrap cria (created=true); segunda chamada created=false sem escritas; count=1; replace incondicional troca o hash.
- Leg DB `contract::bootstrap::tests::db_` 13/13 em PG18 descartável (pool bypass, como roda no CI).
- `cargo fmt/clippy/test --workspace` verdes; oráculo PASS (170); probe code lê 14.

## Não-objetivos
Wildcard expirado; TenantTx/multi-fase; outros repositórios; executar o flip (ato do SWE); mudar envs do Coolify.

## Preservado (declarado)
Respostas 201/409 do bootstrap, payload do status, semântica de recovery (substitui hash existente), advisory lock e guard atômicos, IDs gerados no app.
