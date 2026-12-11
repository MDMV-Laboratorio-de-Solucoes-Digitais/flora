# Analyze — 192 UI de troca forçada de senha (gate pré-implementação)

**PASS — sem conflitos.** Consistência spec→plan→tasks verificada contra o código em 2026-12-11:

- Backend da spec 191 já mergeado e promovido (#795/#797): payload do login carrega `must_change_password`, endpoint `POST /auth/change-password` autenticado com 401/422 — nenhum contrato novo necessário.
- `enforceAuth` é o único ponto de redirect do `(app)` (onMount + `$effect` com dependências explícitas) — FR-007 cabe sem middleware novo.
- `isValidFloraPassword` espelha a policy do servidor (mesmo arquivo citado no comentário dela) — FR-004 reusa sem divergência.
- `ApiClient` aciona `lockSession()` em qualquer 401 — FR-005 exige fetch direto na página (padrão já usado pela página de login para o próprio login).
- R1 satisfeito: `decision.md` com `Veredito: go`; identidade via `.specify/feature.json` = `specs/192-forced-password-ui`.
