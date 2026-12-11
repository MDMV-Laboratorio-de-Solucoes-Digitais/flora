# Decision — 198 importação de tarefas em JSON

**Veredito: go** (backend v1 conforme shape.md; UI de import é follow-up nomeado).

- Fecha a metade "import" do par P1 import/export do ROADMAP reusando a semântica e os guardas já provados do import CSV — superfície nova mínima sobre fundação existente.
- Critério 80/20 (Anexo F): candidato `IMPORT-216a` IMPLEMENTAÇÃO, 3 × 3 × 3 × 2 × 3 = **162/3125** (re-pontuado após a pesquisa revelar o import CSV: esforço cai de 1 p/ 2 e confiança sobe de 3 p/ 3 com a validação compartilhada; derrotado no ciclo 215 pelo placar maior da auditoria).
- Risco contido: nenhuma migração, nenhum formato existente muda; erro de banco aborta a tx inteira como no CSV.
