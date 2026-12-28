# Release — 232-e2e-factory-isolation

- **Slug:** `232-e2e-factory-isolation`
- **SemVer (documental):** PATCH — correção de teste E2E (isolamento de fixtures/rate limit); sem mudança de produto, API, UI ou schema.
- **Changelog:** `test(e2e)` — `factory-read-permission.e2e.ts` intercepta todo `**/api/**` no browser, zera requests ao bucket de rate limit da API nos cenários de permissão e renomeia os testes para não superafirmar cobertura do proxy.
- **Rollback:** reverter commit; sem migração/estado.
