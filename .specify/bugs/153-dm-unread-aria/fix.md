# Fix — 153: naming ARIA do selo de não lidas

- Adicionar `role="status"` ao `<span>` do selo por conversa, que já possui `aria-label`.
- `status` é um role que aceita nome do autor; o leitor de tela passa a anunciar `Não lidas: N` de forma válida, sem alterar o texto visível nem os seletores `getByLabel` do e2e.
- Não alterar contagem, store, backend ou CSS além do atributo.
- Rollback: remover o atributo; sem dados.
