# Validate — 207 Playwright browser cache (R4)

**Veredito: aprovado** (mudança de CI mínima e aditiva; prova de hit fica para as runs seguintes).

- [x] Steps de cache antes dos installs, com path/chave corretos e `actions/cache@v4` (mesma action/versão já usada no repo).
- [x] Nenhum guard enfraquecido: canários/path-policy/oráculo/deploy PASS com o diff; nenhum job/check renomeado ou gated.
- [x] Install continua executando sempre (idempotente): restore stale degrada para download, nunca para job quebrado.
- [ ] CI remoto verde com os steps novos + save de cache observado no log do PR — pendente até o PR.
- [ ] ACR independente — pendente até o PR.
- [NV] Taxa de hit real e economia de tempo medida (só observável a partir da segunda run com a mesma chave).
