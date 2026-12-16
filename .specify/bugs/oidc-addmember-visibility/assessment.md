# Bug — add-member não enxerga usuário pré-membership sob FORCE RLS (2026-12-16)

## Sintoma (observado)

Primeiro login SSO real do Seed concluiu (JIT criou o usuário do IdP:
log `New user registered via OIDC`, DB de staging com 2 usuários,
1 vinculado por subject, **0 memberships** para o e-mail — o admin
local do reset usa outro e-mail). A tela `/select-org` lista vazia,
como esperado para usuário sem vínculo.

## Causa (leitura de código)

`POST /roles/members` (add-member) resolve o usuário existente via
`find_by_email_in_tx` — SELECT pool-direto em `users`. Sob o pool
`flora_app` com FORCE RLS, a policy restritiva de `users`
(membership-exists na org do GUC) torna invisível qualquer usuário
sem membership naquela org: o add-member falharia `UserNotFound`
justamente para o caso que precisa funcionar (vincular o usuário
OIDC recém-provisionado). Mesma classe no provisionamento tenant-
scoped: `create_in_tx` com INSERT pool-direto dentro da tx viola o
`WITH CHECK` antes de a membership existir.

## Comportamento preservado

- Busca por e-mail no add-member continua global (e-mail é UNIQUE
  global); a variante definer nunca retorna `password_hash`
  (callers atuais não dependem dele: guarda de duplicidade e
  vínculo por id/e-mail).
- Provisão tenant-scoped segue na mesma transação do membership
  (a função definer executa dentro da tx do chamador).
