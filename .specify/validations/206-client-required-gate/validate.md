# Validate — 206 promote client suite to required gate (R4)

**Veredito: aprovado** (mudança de gate mínima, provada localmente; prova remota no PR).

- [x] Pré-condição cumprida: suíte client verde antes da promoção (15/15 local na worktree; verde também no ciclo 205).
- [x] Nenhum contexto de check renomeado/criado: steps novos dentro do job required existente `frontend-build`; gate-proof segue último step.
- [x] Oráculo + canários + path-policy + deploy guard PASS com a mudança (nenhum deles enfraquecido — nenhum arquivo deles tocado).
- [x] Orçamento de tempo: job de 20 min comporta install do Chromium + suíte (~1–2 min observados localmente para a suíte).
- [ ] CI remoto `frontend-build` verde COM os steps novos no head exato do PR — pendente até o PR (é a prova central deste ciclo).
- [ ] ACR independente — pendente até o PR.
- [NV] Flakiness do browser mode em runners novos (primeira exposição do projeto client ao CI).
