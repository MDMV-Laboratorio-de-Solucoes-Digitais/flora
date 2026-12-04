# Release - 149: Rascunho de DM não vaza entre conversas

- **Versão**: `0.26.5 -> 0.26.6` (patch)
- **Tipo**: correção de UI (FR-001..FR-005)
- **Status**: proposto (tag e bump de manifestos ficam com o SWE)
- **Changelog**:
  - fix(dms): limpa o rascunho do composer ao trocar de conversa, evitando enviar texto digitado para outro peer.
  - test(e2e): reproduz tipo-em-A → troca-para-B → composer vazio no smoke de DMs.
- **Evidência**: `.specify/validations/149-dm-draft-reset/evidence.md`; `.specify/validations/149-dm-draft-reset/validate.md`.
- **Rollback**: revert do merge em `dev`; sem migration/dados.
