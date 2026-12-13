# Decision: release automático a cada merge em main

- **Slug**: 218-auto-release-main
- **Decided**: 2026-12-13
- Verdict: go
- **Artifacts reviewed**: intake.md ✓ · research.md ✓ · problem.md ✓ · concept.md ✓ (`.specify/assessments/218-auto-release-main/concept.md@2026-12-13`)
- **Scale**: rota curta — 1 eixo sequencial (`capacidades-e-restrições`) · 7 itens · completa com shape mínimo

Resposta factual à pergunta do operador: **não está assim** — hoje o release é manual por tag (bump via PR + tag do SWE), sem cog nem release-please `[EV-local]` (research C1–C4).

## Scorecard

| Criterion | Rating | Justification |
|---|---|---|
| Problem validity | adequate | Preparação mecânica manual provada no 1º ciclo (promoção+bump+tag, zero tags `[EV-local]`); frequência baixa de releases limita o teto. |
| Evidence strength | strong | Estado atual `[EV-local]` completo + 3 fontes primárias lidas (release-please, cocogitto, GitHub Docs) `[EV]`. |
| Value vs. cost of inaction | adequate | Derivação versão/changelog é a parte errável por lote; a inação é barata porque releases são raros — daí adequate, não strong. |
| Feasibility / appetite fit | strong | Option 2 é `small`: 1 workflow de preparação, zero segredo novo, `release.yml` e lockstep intocados. |
| Strategic fit | adequate | Alinha ao histórico CC (27/30 `[EV-local]`) preservando Tier 4 e a topologia `dev→main`; não entrega o literal "sem humano" (NC-1). |
| Risk posture | adequate | Superfície é rascunho/artefato; os riscos carregantes (token, ancestralidade, governança) estão concentrados na Option 3 evitada. |

Lock check: ① problem adequate ✓ · ② evidence strong ✓ · ③ `Recommended option: Option 2 ≠ none` ✓.

## Disposition matrix

| Item | Disposition | V | P | D | I | Justificativa (1 linha) |
|---|---|---|---|---|---|---|
| 1. Preparação automática no merge em `main` (versão sugerida + changelog em rascunho) | ADOPT | A | A | A | A | Corta a derivação mecânica errável; zero commit em `main`, zero segredo novo. |
| 2. Validação de Conventional Commits no caminho de promoção | ADOPT | A | A | M | A | Falha visível cedo sobre histórico já 27/30 CC; atrito é o risco medido (A2). |
| 3. Manter `release.yml` de tag (SBOM/draft/verify) e a fonte única de versão | ADOPT | A | A | A | A | Pipeline fail-closed provado é ativo; automação nova não deve substituí-lo. |
| 4. Auto-tag/auto-release a cada merge em `main` | AVOID | A | B | M | B | Tier 4 humano (NC-1 `[NV]`), token padrão não dispara o pipeline (NC-2 `[NV]`), quebra ancestralidade. |
| 5. release-please (Release PR em `main`) como autoridade de versão | AVOID | B | M | M | B | Declara não tratar branch management complexo `[EV]`; pousa commits fora da promoção `dev→main`. |
| 6. PR automático de bump por bot para `dev` | DEFER | M | M | M | A | Depende do fluxo de aprovação de PRs do token; só com valor da preparação provado. |
| 7. Emendar a governança Tier 4 para permitir automação total | DEFER | B | B | B | M | Portaria própria do operador (NC-1); sem ela, Option 3 permanece evitada. |

Counts: DEFER 2 · AVOID 2 · REJECT 0 (7 itens; regra ≥8 não se aplica).
Divergência disposição↔veredito: os itens AVOID/DEFER descrevem a automação total rejeitada/adiada; o `go` cobre somente a Option 2 recomendada.

## Verdict & Rationale

**go** — specify Option 2. O estado atual não é o enunciado (C1–C4 `[EV-local]`), mas a automação literal pedida colide com três fatos primários: governança Tier 4 de tags, não-disparo do pipeline por tag via token padrão e o invariante de ancestralidade `main⊂dev`. A Option 2 entrega a parte mecânica (derivação SemVer + changelog do lote a cada merge) sem tocar em nenhuma das três travas; o ato humano restante (bump+tag) é exatamente o que a governança reserva.

## If go — Handoff to `/speckit.specify`

- **Problem**: preparação de release (versão + changelog do lote promovido) é mecânica manual repetida, misturada ao ato humano que a governança quer preservar.
- **Chosen approach**: a cada merge em `main`, derivar próxima versão + changelog do lote em rascunho revisável, sem pousar commit em `main` e sem segredo novo; liberação segue humana via tag no pipeline existente.
- **In scope**: workflow de preparação pós-merge em `main`; config mínima da derivação (changelog/versão); validação CC no caminho; rascunho/artefato por merge; prova no próximo merge real.
- **Out of scope**: auto-tag/auto-release; GitHub App/PAT; PR de bump por bot (item 6); emenda Tier 4; qualquer alteração em `release.yml`, required checks ou topologia.
- **Success metrics**: merge em `main` ⇒ rascunho com versão sugerida + changelog legível do lote, zero intervenção; zero commits automáticos em `main`; caminho humano encurtado para revisar+bump+tag.
- **Carried-forward unknowns**: NC-1 (governança do auto-tag) e NC-2 (credencial de bot) — `[NV]`, bloqueiam somente a Option 3; A1/A2 do concept.md (template/autores sobre merge commits; atrito da validação CC) a validar no specify/primeiro run.

## Auditoria lexical (§7)

- `Verdict: go` presente e uniforme (EN canônico) ✓ · contagem DEFER/AVOID/REJECT = 2/2/0 registrada ✓
- Trava conferida: problem adequate ✓ · evidence strong ✓ · `Recommended option ≠ none` ✓
- Nenhum `strong` sustentado por `[NV]`/`[INF]` (evidence/feasibility assentam em `[EV-local]` + primárias `[EV]`) ✓ · NC-1/NC-2 `[NV]` não sustentam nenhum critério acima de NC fora do seu escopo ✓
- `Concept:` declarado ✓ · `Artifacts reviewed:` completo ✓
- Menções a specify apenas com R1 ao lado (gatilho do operador + este `Verdict: go`) ✓
