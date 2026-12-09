# Analyze — 183 (read-only)

- Rota `/me` precisa preceder `/{id}` no router (senão `me` vira id).
- Guarda NÃO pode ser `require_org_reader_in_tx` (exige org:read|org:admin — Viewer sem org:read ficaria sem resposta justamente quando precisa); membership-only dedicada.
- Canonicalização no servidor evita a UI conhecer nomes legados; o helper tolera legado mesmo assim (defesa em profundidade).
- Risco: vazamento entre orgs no store -> chave de contexto = organizationId (padrão RoleStore) + limpeza em troca/logout; provado por teste unitário.
- Sem mudança de schema; frontend-build segue required e verde.
