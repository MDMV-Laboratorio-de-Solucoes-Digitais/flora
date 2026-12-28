# Release — tasks-page-layout

- **Slug:** `tasks-page-layout`
- **SemVer (documental):** PATCH — correção de layout responsivo da página `/tasks`; sem mudança de API/schema/backend.
- **Changelog (bug → entrega):**
  - `fix(tasks)`: painel "Workspace e criação de tarefa" vira faixa compacta em grid responsivo acima do quadro; o quadro ocupa 100% da largura útil e as 3 colunas (`A fazer`, `Em andamento`, `Concluído`) se ajustam com `min-w-[260px] flex-1 basis-0`, com scroll horizontal apenas interno em telas estreitas.
  - `fix(tasks)`: cabeçalho/atalhos com `flex-wrap`; cartões com título `min-w-0 break-words` e badge de responsável truncável com `title`; padding responsivo (`p-4 sm:p-6`) e `min-h-full`.
  - `test(e2e)`: regressão `tasks-layout.e2e.ts` cobre 1400×900 (3 colunas dentro do quadro, sem scroll horizontal, criação acima, sem overflow), 900×700 (sem overflow do documento) e axe WCAG 2.2 AA; capturas antes/depois 1400×900.
- **Rollback:** reverter os 3 commits de código/teste (`095a0a0bd`, `d0bef340b`, `b3d82254f`); sem migração/dados. As classes são restritas ao markup da página e do quadro.
- **Comunicação:** PR em `dev` com kit visual MDMV, mídia antes/depois e evidência; após merge em `dev`, o PR #996 (`dev → main`) é reatualizado e babysitado; merge em `main`/deploy permanecem Tier 4/SWE.
