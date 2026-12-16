# Analyze: 228 — Settings: criar organização e workspace com retorno real

**Read-only.** Consistência spec → plan → tasks contra o código vigente (`github/dev@6e50a631e`).

## Findings

1. **Cobertura FR → T**: FR-001/002 → T002; FR-003/004 → T002+T004; FR-005 → T002+T004 (guarda `isSubmitting` preservada); FR-006 → T003+T005. Sem FR órfão.
2. **Contrato do endpoint confere**: `CreateOrgRequest { name, slug, settings? }` em `flora-api/src/routes/org.rs:29-36`; o fluxo canônico `select-org` já envia `{name, slug}`. Nenhuma mudança de backend necessária.
3. **i18n**: existem `org.created`, `error.createOrganization`, `workspace.createTitle`; faltam chaves de workspace para sucesso/erro → T001 as adiciona (única edição compartilhada entre US1/US2, por isso é foundational).
4. **Risco nomeado**: o teste de componente precisa mockar `$app/navigation` apenas se o componente navegar — os dois componentes **não** navegam (só estado local), diferentemente de `select-org`; nenhum mock extra.
5. **Ambiguidade residual**: NC-1 (causa da falha real do workspace em staging) segue `[NV]`; não bloqueia porque o comportamento exigido (erro visível) é verificável em teste e diagnosticável em produção.

## Resultado

**PASS** — sem conflitos; tasks ordenadas e testáveis por história.
