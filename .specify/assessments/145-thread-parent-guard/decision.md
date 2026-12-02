# Decision - 145: Validação do pai de thread

- **Decided**: 2026-12-02 · **Verdict**: go · **Classificação**: `CORREÇÃO`

| Critério | Rating | Justificativa |
|---|---|---|
| Problem validity | strong | handler aceita referências inválidas/cross-tenant comprovadas no código |
| Impact | medium | chat (threads) e integridade multi-tenant |
| Confidence | high | mudança local + contratos determinísticos |
| Effort | low | ~25 LOC + 3 testes |
| Risk | low | erro 422 só para entradas hoje inválidas; fluxo válido inalterado |

## Escopo
- In: guarda de `thread_id` + contratos + pisos/CI + docs.
- Out: notificações, edição/exclusão, frontend (já só responde a raízes).
