# Validate — 223 responsável no import pela UI (spec 205) (R4)

**Veredito: aprovado** (comportamento provado ponta a ponta na UI real).

- [x] FR-001: seletor rotulado só com `canWriteTasks`, opções de `assigneeOptions`, vazio = nenhum (visto na captura depois).
- [x] FR-002: injeção só onde falta a chave — e2e prova no banco: item sem campo ⇒ `assignee_id` = selecionada; item com `null` explícito ⇒ `IS NULL`; unitário cobre explícito com UUID preservado, não-mutação e não-objetos.
- [x] FR-003: sem seleção o helper é identidade (unitário, mesma referência); diff toca só o handler JSON — import CSV intacto.
- [x] FR-004: nenhum arquivo backend no diff; guardas seguem os da spec 204 no servidor.
- [ ] CI remoto GREEN no head exato + ACR independente — pendentes até o PR.
- [NV] Seletor para o import CSV (coluna do arquivo segue fonte única, por desenho); listas de membros que falham ao carregar (fallback = usuário atual, mesmo do filtro).
