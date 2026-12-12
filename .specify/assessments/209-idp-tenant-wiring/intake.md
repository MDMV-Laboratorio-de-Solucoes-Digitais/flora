# Intake — 209 IdP→tenant wiring

Pedido (operador, pacote "Fechar o Seed"): fiação IdP→tenant. Ciclos autônomos 226 entregaram a paginação de DMs; restam do pacote: tag/release (ato humano), flip RLS `flora_app` (Tier 4), remoção de envs de bootstrap em produção (operacional), validação de carga (host externo `[NV]`) e esta fiação. `organizations.idp_org_id` existe (UNIQUE parcial) com repositório pronto, mas nenhum caller em `flora-api` — todo login OIDC nasce com sessão nil e exige seleção manual de org.
