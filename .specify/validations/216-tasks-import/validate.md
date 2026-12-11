# Validate — 216 importação de tarefas em JSON (spec 198) (R4)

**Veredito: aprovado** (semântica espelhada do CSV provada por contrato nos dois formatos).

- [x] FR-001/002/003 provados pelo leg tasks 14/14: válidas criadas com status, inválidas puladas nas posições exatas do array, cross-org 422 com zero linhas criadas; guardas idênticos aos do CSV por construção (mesmo preâmbulo).
- [x] FR-005: contrato do CSV verde sem alterar uma asserção (extração semântica-idêntica); piso tasks 13→14 lockstep, oráculo PASS (162).
- [x] FR-004 por inspeção: rota com o mesmo `DefaultBodyLimit` do CSV; payload malformado segue o 422 padrão do `Json` do axum.
- [ ] CI remoto GREEN no head exato do PR + ACR independente — pendentes até o PR.
- [NV] UI de import em JSON (follow-up frontend nomeado); títulos com prefixo de fórmula via JSON são literais por desenho (sem restore); `assignee_id` fora do payload v1 (paridade com CSV).
