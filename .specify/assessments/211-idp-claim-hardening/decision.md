# Decision — 211 IdP claim hardening

Veredito: go

- **Problema [EV]**: resíduos determinísticos da ACR do 227 (cobertura do fallback incompleta, misconfig silenciosa de claim reservada, `workspaceId` stale no login) — evidências e callers em `research.md`.
- **Classificação**: `CORREÇÃO` — fecha advisories com comportamento observável (startup falha fechado em misconfig; workspace nunca vaza entre sessões) e regressões pinadas por teste.
- **Score 80/20**: impacto 2 × confiança 5 × fechamento 1 × esforço⁻¹ 5 × risco⁻¹ 4 = **200/3125** (maior eleito; races catch-up×load-older do 226 = 128, prep SECURITY DEFINER = 96, auditoria = 72, cursor tupla = 72). GOV vedado neste ciclo (último GOV=225; teto 1/5 libera só no 230).
- **Consumidor nomeado:** operador que habilitar `FLORA_OIDC__IDP_ORG_CLAIM` (misconfig falha no startup, não em silêncio) e qualquer usuário trocando de sessão/org no cliente.
- **DoD:** os 4 itens com testes verdes (units de config, contrato estendido na leg `auth`, unit de `AuthState` no projeto `server`); nenhum comportamento bem-sucedido muda; tríade de merge (CI verde no head exato, evidência, ACR).
- **Rollback**: reverter o merge (nenhum estado persistido novo; workspace limpo é comportamento de cliente).
- **Fora de escopo**: timing-oracle de contagem de queries do resolver (aceito na ACR do 227); races catch-up×load-older do 226; qualquer mudança no fluxo com a feature desligada.
