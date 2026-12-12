# Define — 207 axe nas variantes ?error= do login

- **Problema:** as mensagens de erro do login via `?error=` (spec 213) nunca foram auditadas; uma violação nelas passaria verde.
- **Sucesso verificável:** o spec de axe audita `/login?error=session_expired` e `/login?error=<outro>` (fallback SSO) com zero violações, asseverando a mensagem visível antes de cada auditoria.
- **Não-objetivos:** mudar qualquer UI/produto (só teste); auditar variantes de erro de submit (mensagens pós-interação já cobertas pelo fluxo do seed-flow não têm auditoria dedicada — fora do escopo).
