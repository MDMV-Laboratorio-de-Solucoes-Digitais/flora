# Decision - 155: realtime de edição/exclusão

**Veredito: go**

## Decisão 80/20

`IMPLEMENTACAO`: `impacto 4 × confiança 5 × fechamento 4 × esforço⁻¹ 3 × risco⁻¹ 4 = 960/3125`.

- **Consumidor**: participante com `/dms` aberto; vê edição e exclusão do par sem reload.
- **Fechamento**: completa o trio de operações de DM em tempo real (create 154, update/delete 155); não fecha presença, catch-up incremental ou multi-instância.
- **Confiança**: reusa alvo/assinatura/listeners já validados; REST continua autoritativo.
- **Risco**: update/delete só para participantes; payload delete sem autor é suficiente para remover; sem schema.

## DoD

Alice com conversa aberta; Bob edita a mensagem -> Alice vê conteúdo novo e badge “editada”; Bob exclui -> linha some e preview recalcula; assinatura de não participante continua rejeitada; canais e REST inalterados; gates locais e e2e de dois usuários passam; sem migration/dependência.

## Artefatos

`specs/155-dm-realtime-edit-delete/*`, validação/release/STATE.