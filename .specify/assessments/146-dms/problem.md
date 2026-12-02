# Problem - 146: DMs 1:1 por organização

1. **Funcionalidade ausente**: `/dms` é um card de indisponibilidade; não há modelo, tabela, repositório nem rota de conversa direta.
2. **Sem isolamento de par**: mensagens de canal (`messages`) exigem `channel_id` e não representam um par de usuários; usar canais privados improvisados duplicaria RBAC e deixaria o par sem identidade canônica.
3. **Risco de vazamento cross-tenant**: sem `organization_id` denormalizado e sem checagem de participação, qualquer UUID de conversa permitiria ler/escrever mensagens de outra organização ou de terceiros.
4. **Idempotência**: abrir a mesma DM duas vezes deve devolver a mesma conversa; sem restrição única no par ordenado, surgem duplicatas e históricos divididos.
5. **UI inutilizável**: sem API não há como listar pares, abrir conversa ou enviar mensagem; a promessa do item P0 fica sem entrega.
