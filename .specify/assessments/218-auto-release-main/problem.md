# Define — 218 release automático a cada merge em main

## Inputs used
intake.md · research.md (eixo único `capacidades-e-restrições`, rota curta) · estado vivo do repo em 2026-12-13

## Problem statement

A preparação de cada release — derivar a próxima versão SemVer e o changelog a partir do lote de commits promovido, e montar o rascunho publicável — é trabalho mecânico manual repetido a cada promoção, enquanto a parte que a governança quer humana (decidir liberar e taggear) está misturada à parte mecânica. Não existe canal que transforme um merge em `main` num artefato de release revisável: ou o operador faz tudo à mão (3 atos no primeiro ciclo: promoção, bump, tag), ou a automação ingênua pousaria commits/tag automáticos fora da topologia `dev→main` e da reserva Tier 4 de tags.

## Affected users & stakeholders
- SWE/operador: quem promove, bumpa e taggeia hoje; consumidor direto da preparação.
- Revisores/manutenção: quem lê o release publicado (notas + SBOM verificável).
- Governança do repo: ADR-0003/AGENTS.md reservam tags/releases ao humano — restrição, não stakeholder acionável.

## Evidence of problem (research)
- Zero tags; release só por tag manual; bump por PR manual — `[EV-local]` (C1–C3).
- Histórico CC denso o bastante para derivação mecânica (27/30) — `[EV-local]` (C8).
- Auto-tag via token padrão nem dispararia o pipeline existente — `[EV]` docs GitHub (C7).

## Goals
- Cada merge em `main` produz, sem ato humano, um artefato de release revisável: próxima versão sugerida derivada do histórico + changelog do lote, em rascunho.
- A decisão de liberar continua humana e única: aplicar a tag, que dispara o `release.yml` existente inalterado.
- Nenhum commit automático pousa em `main` fora da promoção `dev→main`; nenhuma credencial nova é exigida.

## Non-Goals
- Tag/release totalmente automáticos a cada merge (exige emenda de governança + credencial de bot: NC-1/NC-2, não resolvidos aqui).
- Substituir o `release.yml` (SBOM, draft, verify) ou o assert de lockstep.
- Mudar a topologia `dev→main`, os required checks ou a fonte única de versão.
- release-please como autoridade de versão na `main` (Release PRs pousam fora da promoção).

## Success metrics
- Após um merge em `main`, existe um rascunho/artefato com versão sugerida + changelog do lote, gerado sem intervenção.
- O caminho humano encurta para: revisar → bump (se o rascunho ainda não o trouxer) → tag → pipeline existente verde.
- Zero commits automáticos em `main`; zero segredos novos; `release.yml` intocado.

## Cost of inaction
Baixo em frequência (releases raros), mas cada ciclo repete derivação manual de versão/changelog sobre dezenas de commits e mantém o desenho esperado pelo operador como folclore não codificado — o mesmo modo que deixou o item aberto até o primeiro ciclo real.

## Constraints
- Tier 4: tags/releases/promotion são atos humanos/SE (AGENTS.md) — automação total fora de escopo sem emenda própria.
- `GITHUB_TOKEN` não dispara workflows em eventos subsequentes `[EV]` — desenho deve evitar auto-tag por construção.
- Topologia: `main` ancestral de `dev` antes de cada promoção; commits fora dela quebram o invariante.
- Fonte de versão única (`workspace.package.version`, 6 pacotes) e assert de lockstep no `release.yml`.

## "Pronto parece"
O operador mergea a promoção e encontra a próxima versão e as notas do lote já derivadas, prontas para revisão; ele aplica bump+tag quando decidir liberar, e o restante (release + SBOM) acontece como hoje. Herdado do research: NC-1/NC-2 seguem `[NV]` como Open Questions (bloqueiam só a automação total); NC-3 resolvida (fonte única; 1 release por lote).
