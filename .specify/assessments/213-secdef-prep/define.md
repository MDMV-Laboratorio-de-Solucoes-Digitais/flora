# Define — 213 SECURITY DEFINER prep

## Problema
Sob o flip ADR-0006 (pool `flora_app` `NOBYPASSRLS` + FORCE RLS), todo lookup pré-tenant em pool retorna 0 linhas sem GUC: autenticação inteira quebra antes de existir tenant. Faltam as funções definer nomeadas como pré-requisito desde a migration da RLS.

## Conceito
Migration `20261212000001` cria 7 funções `SECURITY DEFINER` (search_path fixo, `REVOKE ALL FROM PUBLIC`, grant só a `flora_app` quando o role existe) owned por role dedicado `flora_secdef` (`NOLOGIN BYPASSRLS`, criado com guarda; seção autoritativa correspondente no script de bootstrap do SE): sessão por jti (full row), usuário por subject/email **sem** `password_hash` (NULL), usuário full-row só para password-auth, membership por usuário(+org), org por `idp_org_id`. Os métodos de repositório pool correspondentes passam a chamar as funções — comportamento idêntico sob superuser hoje; contrato prova o comportamento sob `SET LOCAL ROLE` sem GUC **antes** de qualquer flip.
