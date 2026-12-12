# Define — 191 must_change_password

- **Problema:** credencial inicial conhecida pelo admin provisionador permanece válida indefinidamente para o usuário provisionado.
- **Sucesso verificável:** usuário criado pelo fluxo de membros nasce com flag; login por senha sinaliza `must_change_password:true`; `POST /auth/change-password` com a senha atual correta + nova válida limpa o flag e o próximo login sinaliza `false`; senha atual errada → 401, nova fraca → 422.
- **Não-objetivos v1:** UI de troca forçada (follow-up frontend), expiração temporal do flag, aplicação a usuários OIDC/bootstrap (só provisionamento local por admin), links de convite SMTP (depende de e-mail).
