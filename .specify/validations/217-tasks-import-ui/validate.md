# Validate — 217 UI de importação de tarefas em JSON (spec 199) (R4)

**Veredito: aprovado** (fluxo real de importação exercitado ponta a ponta no browser).

- [x] FR-001/003: botão "Importar JSON" → arquivo em memória → endpoint da spec 198 → resumo pt-BR com erro por item e card criado no board (e2e verde + screenshot conferido).
- [x] FR-002 por inspeção do handler + e2e do caminho feliz: parse protegido e forma inesperada retornam `error.importTasksJsonInvalid` antes de qualquer chamada (o ramo de sucesso exercita o parse real).
- [x] FR-004: `isImporting` compartilhado e `apiErrorMessage('error.importTasks')` idênticos ao fluxo CSV; diff não toca o handler CSV.
- [x] FR-005: suítes unitárias reexecutadas verdes (153/32); check/lint/build PASS.
- [ ] CI remoto GREEN no head exato do PR (job advisory `e2e-browser` roda o spec novo) + ACR independente — pendentes até o PR.
- [NV] Arquivo JSON >10MiB pela UI (limit do servidor responde 413 genérico via `apiErrorMessage`); Safari/iOS; arrastar-e-soltar (não-objetivo).
