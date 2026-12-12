# Shape — 207 axe nas variantes ?error= do login

1. **Caso novo** em `workspace-password-routes-a11y.e2e.ts`, logo após o caso público: mesmo contexto sessionless (`browser.newContext()`), loop sobre os dois códigos (`session_expired`, `sso_failed`), asseverando a mensagem i18n visível e o axe WCAG 2.2 AA com zero findings por variante.
2. **Título do describe** atualizado com a spec 207.
3. Nenhum outro arquivo muda; nenhum limite/gate tocado.
