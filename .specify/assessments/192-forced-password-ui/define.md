# Define — 192 UI de troca forçada de senha

- **Problema:** usuário provisionado por admin entra no Flora com a senha inicial conhecida e nunca é levado a trocá-la; a spec 191 protege só consumidores de API.
- **Sucesso verificável:** login por senha com `must_change_password:true` pousa em `/change-password`; o guard do `(app)` devolve para lá quem tentar navegar com o flag ligado; senha atual errada mostra erro em pt-BR sem derrubar a sessão; nova fraca/diferente da confirmação/igual à atual é recusada no cliente; sucesso limpa o flag (persistido) e segue para `/select-org` ou `/tasks`.
- **Não-objetivos:** troca voluntária fora do fluxo forçado (sem flag, a página redireciona para fora — settings é follow-up), revogação de sessões antigas pós-troca (ciclo backend próprio), qualquer mudança no backend.
