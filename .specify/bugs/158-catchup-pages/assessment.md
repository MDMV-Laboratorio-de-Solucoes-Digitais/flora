# Assessment - 158: catch-up limitado a 100 mensagens

- **Origem**: ACR157 P3.
- **Superfície**: `apps/frontend/src/routes/(app)/dms/+page.svelte`, `catchUpConversation`.
- **Reprodução**: gap com >100 mensagens após o último id; fetch único limit 100 retorna só a página mais antiga; as mais recentes ficam invisíveis até reload.
- **Impacto**: usuário com muitas mensagens perdidas não recupera tudo.
- **Classificação**: `CORRECAO`.