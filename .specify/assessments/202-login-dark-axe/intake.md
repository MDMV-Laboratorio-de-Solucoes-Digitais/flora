# Intake — 202 axe do login público e do dark mode das rotas de senha

- **Origem:** `[NV]`s nomeados nos ciclos 214 (login público fora do axe por não haver sessão aplicável) e 218 (dark mode das rotas de senha não auditado).
- **Estado:** o gate de axe cobre `/change-password` e a seção Senha em light mode (spec 196), mas a página de login (superfície pública de entrada) e as variantes em dark mode das duas rotas de senha nunca foram escaneadas.
