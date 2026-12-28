# Fix — e2e-factory-isolation

- `apps/frontend/tests/e2e/factory-read-permission.e2e.ts`: substituir os dois `page.route` específicos por um único handler `**/api/**` que:
  - devolve o JSON determinístico de `/api/v1/roles/me` (permissões `factory:read` ou `org:admin` conforme cenário);
  - devolve `ok.json`/403 para `/api/factory-jobs`;
  - responde `{}` 200 para os demais endpoints de layout, sem tráfego até a API real.
- Instalar `StubWebSocket` via `addInitScript` para impedir que o `WsClient` abra handshake WebSocket contra a API compartilhada durante os cenários.
- Renomear os testes para deixar explícito "(fixtures no browser)" e que o proxy real é coberto no Vitest (`factory-jobs-server.test.ts`).
- Sem alteração em `flora-api`, middleware de rate limit, `playwright.config.ts`, CI ou código de produto.
