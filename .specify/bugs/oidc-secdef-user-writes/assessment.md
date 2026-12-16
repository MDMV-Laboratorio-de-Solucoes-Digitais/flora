# Bug — escrita de usuário OIDC bloqueada pelo RLS sob flora_app (2026-12-16)

## Sintoma (observado)

Login SSO em staging após #970–#975: callback com **500 sem linha de
erro da aplicação** (log completo da janela colado pelo operador,
2026-12-16T02:11Z). As camadas anteriores (cookie cross-site, troca de
código, claims via userinfo) estão provadas por logs/sondas.

## Causa

A tabela `users` tem FORCE RLS com policy restritiva baseada em
membership (schema conferido no DB de staging pelo operador). Sob o
pool `flora_app` (NOBYPASSRLS, pós-flip de 14/12):

- `set_oidc_subject_if_absent` (UPDATE pool-direto) não enxerga linhas
  sem GUC/membership → 0 rows → `Unauthorized`;
- `create()` (INSERT pool-direto) viola o `WITH CHECK` da policy para
  usuário ainda sem membership → erro de banco → 500 sanitizado.

Os lookups pré-tenant (`flora_lookup_user_*`) já eram SECURITY DEFINER
(spec 213); faltavam as duas escritas de provisioning JIT. O único
caller de `create()` é `resolve_oidc_user`; criação tenant-scoped usa
`create_in_tx` (existente, intocado).

## Comportamento preservado

- Mesmas semânticas de CAS: bind só quando `oidc_subject IS NULL` e
  usuário ativo; insert devolve a linha criada; duplicidade de
  e-mail/subject continua UNIQUE (erros mapeados como antes).
- Defaults/erros de startup: probe de prontidão passa a exigir 16
  funções (as 2 novas via migration + ownership no DO block; em DBs
  já flipados as roles existem).
