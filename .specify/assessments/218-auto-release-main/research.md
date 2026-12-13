# Research — 218 release automático a cada merge em main

**Evidence confidence (overall): high**

Pergunta decisória: que evidência separa `go` (automatizar) de `kill` (manter manual) / `needs-clarification`? Critério de parada: saturação decisória — estado atual provado localmente `[EV]` e comportamento das duas ferramentas candidatas provado em fonte primária `[EV]`; nenhuma fonte nova mudaria a disposição.

## Camada por eixo (rota curta declarada no intake)

- Eixo único `capacidades-e-restrições` — pergunta: o que o CI/CD faz hoje e o que cog/release-please fariam/reposicionariam sob a topologia `dev→main`? Responsável: orquestrador (sequencial, sem spawn). Selos: `[EV]` fonte primária acessada nesta sessão · `[EV-local]` comando no checkout · `[NV]` não verificado · `[INF]` inferência-síntese.

## Registro de claims (só as carregáveis)

| ID | Afirmação | Selo | Destino |
|---|---|---|---|
| C1 | O release atual NÃO é automático por merge: `release.yml` dispara só em push de tag `v*`, com asserção de forma `vX.Y.Z` e lockstep de versão | `[EV-local]` release.yml:3-6,30-62 | Carregante — responde "Não está assim?" |
| C2 | Não há cog nem release-please configurados (sem `cog.toml`, sem config RP, sem workflow) | `[EV-local]` grep/ls 2026-12-13 | Carregante |
| C3 | Nenhuma tag/release existe; o bump é manual via PR (#895) | `[EV-local]` ls-remote vazio; PR #895 | Carregante |
| C4 | Releases/tags são Tier 4 humano/SE na governança vigente | `[EV-local]` AGENTS.md Governance | Carregante — NC-1 |
| C5 | release-please mantém Release PRs; merge do RP taggeia e cria o GitHub Release; suporta workspace Rust via manifest+cargo-workspace; recomenda squash-merge; declara não tratar branch management complexo | `[EV]` README primário googleapis/release-please | Carregante |
| C6 | `cog bump` determina a versão pelo histórico, anexa changelog, cria commit de versão e tag; GitHub Action oficial faz releases automáticos | `[EV]` README primário cocogitto | Carregante |
| C7 | Eventos de `GITHUB_TOKEN` não criam workflow runs (exceções: dispatch); tag empurrada por token padrão não dispara `release.yml` | `[EV]` GitHub Docs (Triggering a workflow; GITHUB_TOKEN) | Carregante — NC-2 |
| C8 | O histórico é majoritariamente Conventional Commits (27/30 subjects recentes) com merge commits; a árvore de `main` chega por PRs de promoção `dev→main` do SWE | `[EV-local]` git log; PR #886 | Carregante |

Destino dos NCs: **NC-1** segue `[NV]` (decisão de governança do operador — bloqueante apenas da automação total, não da preparação automática). **NC-2** segue `[NV]` (provisão de credencial é ato Tier 4 do SWE — idem). **NC-3** respondida: fonte única `workspace.package.version` (6 pacotes em lockstep, assertada no `release.yml`) `[EV-local]`; granularidade = 1 release por lote promovido, calculada pelo histórico (C6).

## Users & Demand

O consumidor nomeado é o próprio pipeline de release do repo: o SWE (que hoje bumpa por PR e taggearia à mão) e qualquer consumidor do GitHub Release + SBOM. Demanda observada: o desenho esperado foi enunciado pelo operador; a frequência real de releases é baixa (zero tags até hoje, primeira promoção em 2026-12-13) — o custo recorrente é de preparação (changelog + cálculo de versão), não de volume.

## Prior Art

O pipeline atual já é o artefato de um assess anterior (`ci-cd-repaginacao`, decisão ADAPT: preservar a estrutura de confiança, corrigir a execução) — mas nenhum item dele trata automação de release `[EV-local]`. O `release.yml` existente (tag → SBOM CycloneDX checksummado → draft → publish → verify) é deliberado e fail-closed; qualquer desenho novo deve preservá-lo como autoridade, não substituí-lo (assumption registrada em C1/C6).

## Market & Context

Duas ferramentas primárias, ambas Conventional-Commits-native: **release-please** (Google, Apache-2.0) — modelo Release-PR contínuo na branch default, tag+release ao mergear o RP; **cocogitto** — `cog bump` determinístico em CLI, com profiles por modelo de branch e Action oficial de release automático. Diferença decisória: o RP pousa commits na branch-alvo (o PR de release) e declara não gerenciar branch management complexo `[EV]`; o cog cria commit+tag localmente, empurráveis por hooks — ambos colidem, em graus diferentes, com a topologia `dev→main` (ver Data & Constraints).

## Data & Constraints

- **Topologia** `[EV-local]`: `main` só anda por promoção `dev→main` (SWE); invariante operacional = `main` ancestral de `dev` antes de promover. Commit do bot pousado em `main` fora da promoção (PR de release do RP ou commit de versão do cog) quebra essa ancestralidade e exigiria PR de reconciliação `main→dev` a cada release `[INF]` derivado da regra registrada.
- **Governança** `[EV-local]`: tags/releases humano/SE-gated (AGENTS.md) — automação total exige emenda de governança (NC-1), não só YAML.
- **Trigger** `[EV]`: tag via `GITHUB_TOKEN` não dispara o `release.yml` existente; auto-tag exigiria GitHub App/PAT (segredo novo, NC-2) ou encadeamento explícito `workflow_call`/dispatch.
- **Versão** `[EV-local]`: fonte única no manifesto raiz; o assert de lockstep já protege o tag manual.

## Evidence Against the Idea

A automação total por merge compra pouco hoje: releases são raros e curados (lotes de promoção), o passo manual nuclear é um bump de 1 linha + 1 tag, e o custo de preparação (changelog/notas) é pequeno e uma vez por lote. Contra a preparação automática, o risco é cerimônia sem consumidor frequente. A favor dela: o primerio ciclo manual já gerou 3 atos (promoção, bump, tag pendente) e o cálculo SemVer/changelog a partir de dezenas de commits CC é exatamente a parte mecânica e errável. `[INF]` — dois lados registrados; a disposição provisória pondera frequência baixa × custo mecânico por lote.

## Gaps & Open Questions

- NC-1 (governança do auto-tag): `[NV]` — decisão do operador; bloqueia só a automação total.
- NC-2 (credencial de bot): `[NV]` — provisão Tier 4 do SWE; bloqueia só o auto-tag.
- A1 (template/autores do changelog cog contra este histórico de merge commits): validar no specify — `[NV]` não-carregante (falha visível no primeiro run, nunca silenciosa).

## Sources

- `release.yml`, `AGENTS.md`, assess `ci-cd-repaginacao/decision.md`, `git log`/`ls-remote`/`gh pr view 895` (checkout, 2026-12-13).
- Release Please README — https://github.com/googleapis/release-please (consultado 2026-12-13).
- Cocogitto README — https://raw.githubusercontent.com/cocogitto/cocogitto/main/README.md (2026-12-13).
- GitHub Docs — Triggering a workflow / GITHUB_TOKEN — https://docs.github.com/en/actions/how-tos/write-workflows/choose-when-workflows-run/trigger-a-workflow (2026-12-13).
