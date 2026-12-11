# Shape — 196 axe nas rotas de senha

1. **Spec novo** `tests/e2e/password-routes-a11y.e2e.ts` (descoberto pelo `testMatch **/*.e2e.ts`, mesmo projeto chromium/storageState do seed-flow):
   - helper `auditAccessibility(page, route, include?)` espelhando o do seed-flow (settle + tags + summarize + anotação + expect vazio), com `include` opcional via `AxeBuilder.include`.
   - arranjo `mergeStoredAuth(page, patch)`: lê `flora.auth.v1`, funde o patch, grava; usado antes de cada visita.
2. **Caso forçado:** patch `{hasPendingPasswordChange:true}` → goto `/change-password` → heading visível → axe página inteira.
3. **Caso settings:** patch `{authMethod:'password'}` → goto `/settings` → seção visível (heading) → axe com include na section.
4. **Execução local:** stack pré-subida (API binário + preview buildados da worktree, PG18 descartável db `flora`, `PGPORT` p/ psql do setup, `CARGO_TARGET_DIR` compartilhado p/ o mint) ⇒ `bun run test:e2e -- password-routes-a11y` verde com as anotações `wcag-axe` no relatório.
