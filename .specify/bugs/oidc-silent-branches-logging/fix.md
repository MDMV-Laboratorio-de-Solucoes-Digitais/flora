# Fix — WARN em todos os retornos OIDC silenciosos (2026-12-15)

## Mudança (um arquivo)

Arquivo: `flora-api/src/oidc.rs` — `tracing::warn!` antes de cada retorno
listado no assessment: endpoint ausente (`endpoint = name`), kid
ausente/não encontrado, JWK simétrico, algoritmo não permitido
(`alg = ?header.alg`), divergência de algoritmo declarado
(`alg`/`declared_alg` como enums Debug), userinfo/transporte de endpoint
(`endpoint = kind`), issuer divergente na discovery e `id_token`
ausente na resposta.

Verificação pós-fix por varredura programática: nenhum retorno
`OidcProvider` sem warn num raio de linhas no arquivo.

## Fora de escopo

- Nenhuma decisão de aceitação muda; a causa-raiz do 503 de staging só
  será nomeada pelo log da próxima tentativa (comportamento anterior
  inalterado em todos os ramos).
