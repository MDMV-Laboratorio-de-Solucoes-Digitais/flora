# Analyze — 181 (read-only)

- Spec×plan×tasks consistentes; política espelha 177/178 e o seed já concede as permissões de escrita ao Member (sem migração).
- Risco principal: fixtures de contrato com papel vazio atuando nas superfícies (lição do C1 do 177) — mitigado inventariando todos os callers HTTP de channels/files antes do PR e rodando as suítes messaging/files/search/websocket completas.
- WebSocket post path fica fora com follow-up nomeado na spec (não é bypass novo: já existia sem guard de permissão).
- Sem mudança de schema nem de frontend.
