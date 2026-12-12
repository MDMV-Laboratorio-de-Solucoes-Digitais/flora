# Define — 202 axe do login público e do dark mode das rotas de senha

- **Problema:** duas superfícies restantes do fluxo de autenticação/tema fora do único gate de a11y do projeto.
- **Sucesso verificável:** o spec de rotas de senha audita, com zero violações: `/login` em contexto sem sessão, `/change-password` em dark mode e a seção Senha em `/settings` em dark mode (escopo mantido).
- **Não-objetivos:** demais páginas em dark (seed-flow já cobre várias), login com `?error=` (mensagem auditada implicitamente na mesma página), qualquer mudança de produto salvo violação real encontrada.
