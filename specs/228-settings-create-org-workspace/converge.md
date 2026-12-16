# Converge: 228 — Settings: criar organização e workspace com retorno real

**Append-only.** Plano × entregue, conferido em 2026-12-16 no head da branch.

- **Assumption #2 do conceito confirmada:** não há lista reativa de workspaces no componente → a "atualização de lista" da opção B cai para A: mensagem de sucesso + campo limpo. Registrado aqui, não re-decidido em silêncio.
- **Chave i18n extra não prevista no plano inicial:** `workspace.created` (T001 as previa como `workspace.created`+`error.createWorkspace`; ambas entregues).
- **Lints do repo corrigidos durante a implementação:** `isSlugEdited` (unicorn/consistent-boolean-name), `getElementById` → `document.querySelector` nos specs (unicorn/prefer-query-selector) e `replaceAll` em `slugify` (unicorn/prefer-string-replace-all).
- **ACR r1 (corrigido nesta rodada):** asserção de limpeza de campos após 201; variante de botão desabilitado com slug vazio; `role="status"` nas mensagens de sucesso; redação de falha de rede na spec; correções de docs (T001 sem `org.slug`, T007 desmarcado, `format` no plan). Captura antes/depois de UI declarada **blocked** (sem sessão de navegador autorizada em staging para o agente; specs de browser são a evidência).
- **Sem desvio de escopo:** nenhum arquivo de backend, API ou RBAC tocado; nenhum gate alterado.

- **Capturas de UI entregues (headless, Chromium via vitest browser):** par antes/depois dos estados de erro de cada formulário + depois dos estados de sucesso, em `.specify/validations/228-settings-create-org-workspace/screenshots/` (6 PNGs). O 'antes' foi renderizado a partir dos componentes da base `github/dev` (arquivos temporários, removidos); o 'depois' vem dos specs commitados. Legenda: componente real, viewport default do provider, comando de teste da suíte client.
