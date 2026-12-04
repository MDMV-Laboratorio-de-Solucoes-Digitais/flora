# Decision - 154: realtime de DMs

**Veredito: go**

## Decisão 80/20

`IMPLEMENTACAO`: `impacto 5 × confiança 4 × fechamento 4 × esforço⁻¹ 2 × risco⁻¹ 4 = 640/3125`.

- **Consumidor**: membro autenticado com `/dms` aberto, que passa a ver a mensagem do par sem recarregar.
- **Fechamento**: fecha a lacuna explícita de realtime de DMs deixada como non-goal em 151/152; não fecha anexos, grupos, edição em tempo real ou push.
- **Confiança**: o hub e o WebSocket já operam para canais; a extensão é aditiva e o REST permanece autoritativo.
- **Risco**: vazamento entre conversas/tenant é o risco principal, mitigado por validação de participante na assinatura e filtro de organização/alvo no encaminhamento; teste com dois usuários.

## Definição de conclusão (DoD)

Alice com `/dms` aberto na conversa com Bob; Bob autenticado em outro contexto envia uma DM; a mensagem aparece na conversa de Alice sem reload, com preview atualizado e leitura marcada. Assinatura de conversa alheia é rejeitada. `cargo check/clippy`, frontend `check/lint/test:unit/build` e o e2e de dois usuários passam; sem migration, dependência nova ou regressão de canal.

## Artefatos

`specs/154-dm-realtime/{spec,plan,tasks,analyze,checklist,converge}.md`, validação em `.specify/validations/154-dm-realtime/`, release em `.specify/releases/154-dm-realtime/`, STATE append-only.
