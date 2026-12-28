# Checklist — 230-factory-read-permission

- [x] Permissão canônica + alias legado definidos e testados
- [x] Backfill idempotente para Admin existente, sem migration destrutiva
- [x] Authz server-side fail-closed (nega org:admin isolado)
- [x] UI é apenas UX (servidor decide); i18n preservado
- [x] Testes determinísticos, sem segredo/PII, sem dependência nova
- [x] Roteiro + evidência + validate R4 + release R7 + mídia MDMV
