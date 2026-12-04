# Test — 153: naming ARIA do selo de não lidas

- `bun run check`, `bun run lint`, `bun run build` no frontend.
- E2E de 151/152 continua usando `getByLabel('Não lidas: 1')`: o role `status` mantém o nome acessível.
- Axe em `/dms (unread badge)` e `/dms (unread badge)` sem achados.
- Inspeção do DOM: `<span role="status" aria-label="Não lidas: 1">1</span>`.
- Sem backend/migration; sem novos contratos.
