# Validate - 168

Veredito: approve (gates frontend verdes; e2e local 2× PASS; remoto pendente até a CI do head final).

- FR-001 (aguardar o socket WS aberto e inscrito antes de fechar o contexto do par) -> T001, espera pelo frame `DmSubscribed` recebido no WS criado após o reload; frames só fluem após o open e a resposta do servidor prova a inscrição no hub.
- FR-002 (asserção ao vivo, 15s, sem reload) -> T002, trecho existente inalterado.
- FR-003 (sem mudança de produto/gates/retries) -> T002, diff restrito a `seed-flow.e2e.ts`.
- SC-001 -> E1-E3 PASS (check 0/0, lint 0, unit 27/130).
- SC-002 -> E7 PASS: `seed-flow.e2e.ts` verde em 2 execuções consecutivas (4.8m cada) em PG18 descartável, com 23 auditorias WCAG `sem achados` e 35 capturas.
- SC-003 -> E8 CI remota no PR final (advisory `e2e-browser`).

Histórico: a 1ª versão da espera (resposta HTTP de catchup) foi reprovada pela CI remota (E6) e pela ACR (H1); foi substituída.

Rollback: reverter merge (um arquivo de teste).
