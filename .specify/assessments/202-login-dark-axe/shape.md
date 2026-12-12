# Shape — 202 axe do login público e do dark mode das rotas de senha

1. **Caso login público:** novo teste com `browser.newContext()` sem storageState → goto `/login` → prova de renderização pelo placeholder de e-mail → axe página inteira com o helper existente.
2. **Helper `enableDarkMode`** copiado do seed-flow (emulateMedia + theme + classe + settle) e aplicado antes das auditorias dark.
3. **Casos dark:** forçada (mesmo arranjo de flag dos casos light) e settings (mesmo merge authMethod/org + include da section), com labels de rota `(dark mode)` no sumário.
4. **Execução:** suíte e2e local do arquivo (5 casos + setup) verde; nenhuma ordem nova de arquivo (mesmo spec do 196, último entre os de auth que não rotaciona — login público não usa sessão).
