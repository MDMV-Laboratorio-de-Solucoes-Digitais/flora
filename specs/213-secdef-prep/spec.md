# Spec 213 — SECURITY DEFINER prep (ADR-0006 prerequisite)

## Objetivo
Criar e religar os lookups pré-tenant atrás de funções `SECURITY DEFINER` owned por role dedicado `BYPASSRLS`, provando o comportamento sob `flora_app` sem GUC — sem executar o flip de pool (Tier-4).

## Requisitos
- FR-001: Migration cria as 7 funções `flora_lookup_*` (`LANGUAGE sql STABLE SECURITY DEFINER SET search_path = public, pg_catalog`, colunas explícitas, filtros idênticos aos queries atuais, `REVOKE ALL FROM PUBLIC`).
- FR-002: As variantes sem segredo (`..._by_oidc_subject`, `..._by_email`) retornam `password_hash` sempre NULL; somente `flora_lookup_user_for_password_auth` retorna a row completa (incl. hash), executável apenas por `flora_app` quando o role existe.
- FR-003: Ownership das funções = role dedicado `flora_secdef` (`NOLOGIN BYPASSRLS`), criado/garantido por bloco guardado na migration (best-effort com NOTICE) e autoritativamente pelo script de bootstrap; `GRANT EXECUTE` somente a `flora_app` (condicional à existência do role).
- FR-004: Rewiring pool-only: `find_by_jti`, `find_by_oidc_subject`, `find_by_email`, `find_by_user_and_organization`, `find_by_user_id`, `find_by_idp_org_id` passam a ler das funções; novo `find_for_password_auth_by_email` (trait + PG) usado **somente** pelo password-login. Variantes `_in_tx` e escritas intocadas.
- FR-005: Contrato sob `SET LOCAL ROLE` sem GUC: SELECTs diretos nas tabelas ⇒ 0 linhas; funções ⇒ as linhas semeadas; chaves erradas ⇒ vazio; owner conferido; hash presente só na função de password-auth.
- FR-006: Nenhuma mudança de comportamento sob o pool atual (superuser): results idênticos — legs `auth` e `tenant_isolation` existentes verdes sem afrouxamento.

## Não-objetivos
Flip de credencial/pool; wiring de escritas pool; `find_by_id`; mudança nas policies RLS existentes.
