# Validate — 204 workspace export UI (R4)

**Veredito: aprovado** (superfície nova exercitada ponta-a-ponta em browser real headless).

- [x] Botão visível/habilitado com workspace selecionado; desabilitado sem seleção (mesmo predicado do export CSV).
- [x] Download real do endpoint da spec 190 com filename `flora-workspace-<id>-export.json` e JSON válido (workspace/org/seções conferidos no e2e).
- [x] Erros roteados por `apiErrorMessage` com chave i18n nova; sucesso via `tasks.workspaceExported`.
- [x] Gates frontend locais verdes (check/lint/unit/build); nenhuma mudança de backend, gate ou piso.
- [ ] CI remoto GREEN no head exato do PR (incl. `e2e-browser` advisory rodando o arquivo novo) + ACR independente — pendentes até o PR.
- [NV] Safari/iOS (governança manual do floor, fora do CI Chromium).
