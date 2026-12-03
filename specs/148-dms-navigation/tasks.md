# Tasks - 148: Mensagens diretas na navegação autenticada

- [x] **T001** `[148-dms-navigation]` **Item de sidebar** — em `apps/frontend/src/routes/(app)/+layout.svelte`: importar `MessageCircle` de `@lucide/svelte`; inserir `Button href="/dms"` após Arquivos e antes de Notificações, com `aria-label` condicional (`t['nav.directMessages']` apenas colapsado), ícone e `<span>` condicional.
  - **Aceitação**: FR-001/FR-002/FR-003 — sidebar expandida mostra rótulo e href `/dms`; colapsada mantém nome acessível; itens e guards existentes intactos.
- [x] **T002** `[148-dms-navigation]` **Cobertura e2e + axe** — em `apps/frontend/tests/e2e/seed-flow.e2e.ts`: inserir passo entre `/tasks` e `/channels` com role `link`, nome `t['nav.directMessages']`, `href="/dms"`, clique, URL `/dms`, heading `t['dms.title']` nível 1 e `auditAccessibility(page, '/dms')`; incluir colapso/expansão para o `aria-label`.
  - **Aceitação**: FR-004 — cenário passa com seed existente; axe WCAG 2.2 AA sem achados novos.
- [x] **T003** `[148-dms-navigation]` **Evidência** — preencher `.specify/validations/148-dms-navigation/evidence.md` e `captures/` com saídas reais de `check`, `lint`, `test:unit -- --run --project server`, `build`, Playwright alvo, screenshots da sidebar/`/dms` e resumo axe.
  - **Aceitação**: cada gate com saída observada (PASS/FAIL), capturas nomeadas, limitações explícitas.
- [x] **T004** `[148-dms-navigation]` **Validação e release** — preencher `.specify/validations/148-dms-navigation/validate.md` e `.specify/releases/148-dms-navigation/release.md` com veredito, escopo FR-001..FR-004, riscos residuais e `0.26.4 -> 0.26.5`; bump/tag ficam com o SWE.
  - **Aceitação**: validate sem pendências; release com changelog e rollback coerentes com a evidência.
- [x] **T005** `[148-dms-navigation]` **Follow-up ACR** — registrar no ACR do ciclo que a navegação de DMs foi coberta e que não há achados de acessibilidade novos; abrir advisory apenas se a evidência revelar dívida não bloqueante. ACR148: `Verdict: correct`; 3 advisories de teste corrigidos e reexecutados.
  - **Aceitação**: nenhum bloqueante aberto; achados não bloqueantes, se houver, com dono e próximo passo.
