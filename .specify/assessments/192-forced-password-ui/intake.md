# Intake — 192 UI de troca forçada de senha (follow-up da spec 191)

- **Origem:** follow-up nomeado no PR #795/ciclo 209 e na spec 191: backend v1 entrega flag + endpoint, mas sem UI o usuário de browser nunca rotaciona — o controle fica inerte para o consumidor principal.
- **Estado:** `POST /auth/password/login` devolve `must_change_password` (spec 191, já em produção via #797); o login do frontend ignora o campo e segue para `/select-org` (grep: zero referências no frontend).
