# Release - 148: Mensagens diretas na navegação autenticada

- **Versão**: `0.26.4 -> 0.26.5` (patch)
- **Tipo**: feature de UI (FR-001..FR-004)
- **Status**: proposto (tag e bump de manifestos ficam com o SWE)
- **Changelog**:
  - feat(ui): adiciona "Mensagens diretas" à sidebar autenticada, com `href="/dms"` e nome acessível no estado colapsado.
  - test(e2e): cobre link, navegação, heading, estado colapsado e axe WCAG 2.2 AA em `/dms`.
- **Evidência**: `.specify/validations/148-dms-navigation/evidence.md`; `.specify/validations/148-dms-navigation/validate.md`.
- **Rollback**: revert do merge em `dev`; sem migration/dados.
- **Nota**: os manifestos Rust continuam em `0.1.0` e a tag `vX.Y.Z` não é criada por agente; o SemVer acima é documental, como nos ciclos 142–147.
