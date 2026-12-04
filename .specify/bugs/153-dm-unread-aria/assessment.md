# Assessment — 153: naming ARIA do selo de não lidas

- **Origem**: ACR151, advisory P3; `aria-label` em `<span>` sem role é nome proibido pela ARIA e pode não ser anunciado.
- **Superfície**: `apps/frontend/src/routes/(app)/dms/+page.svelte`, selo por conversa do ciclo 151.
- **Impacto**: usuários de leitor de tela podem ouvir apenas o número ou nada; o texto visível continua correto.
- **Não é**: mudança de layout, contagem ou contrato de backend.
- **Reprodução**: no DOM, o selo tem `aria-label="Não lidas: 1"` e nenhum role; a auditoria axe passa, mas a naming é inválida.
- **Classificação**: `CORRECAO`.
