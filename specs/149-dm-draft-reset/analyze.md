# Analyze - 149: Limpar rascunho ao trocar de conversa em DMs

- **Data**: 2026-12-03 · **Modo**: read-only
- **Fonte**: `specs/149-dm-draft-reset/spec.md` × `plan.md` × `tasks.md` × assessment.

## Matriz de consistência

| FR | User story | Tarefa | Verificação |
|---|---|---|---|
| FR-001 (`selectConversation` limpa ao mudar) | US1 | T001, T002 | Inspeção do diff + clique A→B no e2e |
| FR-002 (`openConversation` limpa ao abrir outra) | US1 | T001, T002 | Inspeção do diff + abertura Bob→Carol no e2e |
| FR-003 (`refresh` limpa na auto-seleção) | US1 | T001 | Inspeção do diff (comparação antes de atribuir) |
| FR-004 (mesma conversa e falha de envio preservam) | US2 | T001 | Inspeção do diff + clique repetido/reabertura; fluxo de envio inalterado |
| FR-005 (e2e type A → switch B → vazio; sem backend) | US1, US2 | T002, T003 | Playwright alvo + diff de escopo |

- Órfãos: 0. T003/T004/T005 são evidência/governança e não introduzem requisito novo.
- Conflitos: 0. A spec não pede nada que o plan não cubra e vice-versa.
- Ambiguidades: 0. O gatilho é a mudança de `selectedConversationId`; os três caminhos, os no-ops e a falha de envio estão fixados.

## Constituição e escopo técnico

- Sem Rust: nenhum arquivo em `flora-core`/`flora-api`/`flora-tests` é tocado.
- Sem SQL/migration/`TenantTx`; sem mudança de contrato HTTP ou i18n.
- Frontend declarativo em Svelte 5; estado local `draft` tratado na própria página.
- e2e usa seed existente e limpeza determinística de `dm_*`; sem novo fixture de backend.
- Drift documental: evidence/validate/release serão preenchidos por T003/T004; nenhum outro artefato fora do escopo.

## Veredito

**PASS** — requisitos completos, testáveis, sem conflito, sem backend/migration e sem expansão de escopo.
