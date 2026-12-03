# Analyze - 148: Mensagens diretas na navegação autenticada

- **Data**: 2026-12-03 · **Modo**: read-only
- **Fonte**: `specs/148-dms-navigation/spec.md` × `plan.md` × `tasks.md` × assessment.

## Matriz de consistência

| FR | User story | Tarefa | Verificação |
|---|---|---|---|
| FR-001 (item, href, ícone, posição) | US1 | T001 | Inspeção + assertions de link/href no smoke |
| FR-002 (rótulo expandido / `aria-label` colapsado) | US2 | T001, T002 | Assertions de nome acessível nos dois estados |
| FR-003 (guards e itens existentes preservados) | US1, US2 | T001 | Diff aditivo + smoke das rotas vizinhas |
| FR-004 (e2e + axe sem achados novos) | US1, US2 | T002, T003 | Playwright alvo + `auditAccessibility('/dms')` |

- Órfãos: 0. T003/T004/T005 são evidência/governança e não introduzem requisito novo.
- Conflitos: 0. A spec não pede nada que o plan não cubra e vice-versa.
- Ambiguidades: 0. Posição, texto, ícone, estados e critério de axe estão fixados; não há `[NEEDS CLARIFICATION]`.

## Constituição e escopo técnico

- Sem Rust: nenhum arquivo em `flora-core`/`flora-api`/`flora-tests` é tocado.
- Sem SQL/migration/`TenantTx`; sem mudança de contrato HTTP ou de i18n (chave já existe).
- Frontend declarativo em Svelte 5, seguindo o padrão dos itens vizinhos da sidebar.
- Acessibilidade: WCAG 2.2 AA coberta por `auditAccessibility` e pelo estado colapsado.
- Drift documental: evidence/validate/release serão preenchidos por T003/T004; nenhum outro artefato fora do escopo.

## Veredito

**PASS** — requisitos completos, testáveis, sem conflito e sem expansão de escopo.
