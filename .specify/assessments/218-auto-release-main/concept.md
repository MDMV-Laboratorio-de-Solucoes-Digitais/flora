# Shape — 218 release automático a cada merge em main

## Option 1 — Manter o manual codificado (do-nothing)
Hoje já funciona: promoção do SWE, bump por PR, tag manual, `release.yml` fail-closed. Appetite: `small` (zero). Trade-off: a derivação versão/changelog continua mecânica e manual a cada lote; o desenho esperado segue não codificado. Cai se: o custo por release crescer (volume de promoções) — hoje é baixo.

## Option 2 — Preparação automática no merge, tag humana (recommended)
A cada merge em `main`, um job automático deriva do histórico desde a última tag a próxima versão SemVer e o changelog do lote, e publica isso como rascunho revisável (artefato/draft), validando os Conventional Commits do caminho. Nenhum commit pousa em `main`, nenhuma credencial nova: liberar continua sendo um ato humano único (bump se necessário + tag), e a tag dispara o `release.yml` existente sem alteração. Appetite: `small` (budget: 1 workflow de preparação + config mínima da ferramenta + prova no próximo merge).
- Trade-offs: o bump pode continuar manual quando o rascunho só sugere a versão; a automação cobre a parte mecânica (derivação), não a decisão.
- Rabbit holes: template/autores do changelog contra histórico de merge commits (A1); ruído de commits não-CC ou internos no lote.
- O que a derruba: se o primeiro run produzir changelog inútil/ilegível sobre este histórico — falha visível, nunca silenciosa.

**Recommended option:** Option 2 — preparação automática no merge em `main` (derivação de versão + changelog em rascunho), com tag humana e pipeline de tag existente inalterado.

## Option 3 — Automação total a cada merge (auto-tag/auto-release)
Release-please com Release PR em `main`, ou cog rodando no merge empurrando commit de versão + tag via credencial de bot, disparando o pipeline sem ato humano. Appetite: `medium`. Derrubada por: (a) governança Tier 4 reserva tags ao humano — exige emenda (NC-1 `[NV]`); (b) tag via `GITHUB_TOKEN` não dispara o `release.yml` — exige GitHub App/PAT novo (NC-2 `[NV]`); (c) commits automáticos em `main` fora da promoção quebram o invariante `main` ancestral de `dev`; (d) o próprio release-please declara não tratar branch management complexo `[EV]`. Registrada para reconsideração somente com NC-1/NC-2 resolvidas pelo operador.

## Fora do shape (Out of scope da recomendada)
Auto-tag/auto-release; credencial de bot (GitHub App/PAT); PR automático de bump em qualquer branch; substituição do `release.yml`/SBOM; mudança de topologia `dev→main` ou de required checks; versionamento do frontend (fora do assert de lockstep).

## Assumptions to Validate
- A1: a derivação de changelog/versão sobre o histórico real (merge commits + CC internos) produz notas legíveis com config mínima — primeiro merge em `main` pós-especificação é a prova (`[NV]` até lá).
- A2: validar CC no caminho de promoção ajuda (falha visível cedo) em vez de criar atrito — medir no primeiro ciclo.
- A3: NC-1/NC-2 permanecem fora do escopo; se o operador emendar a governança Tier 4, a Option 3 volta como assess próprio.
