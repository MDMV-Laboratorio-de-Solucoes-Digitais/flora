# Instrução obrigatória - repaginação do CI/CD (todos os projetos ALVO)

**Origem:** proposta do operador (2026-12-08) + assessment `.specify/assessments/ci-cd-repaginacao/` em `flora` (Veredito `go`, escopo `ADAPT`).
**Aplicação:** o próximo ciclo 80/20 de **cada** projeto ALVO (factory, satélites e a própria flora) MUST incluir esta instrução no seu intake/decision, com decisões `ADAPT/ADOPT/DEFER/AVOID/REJECT` por item e evidência medida.

## Regras não negociáveis

1. **Nunca** usar `paths:`/`paths-ignore:` no trigger de um workflow que carrega required check. Workflow que não dispara não cria status e o check required fica `pending` para sempre (merge travado). Path awareness só em nível de job, com um job agregador `if: always()` carregando o nome do contexto required.
2. **Nunca** remover ou enfraquecer required check, piso, timeout, proteção de branch ou validação de deploy. Mudanças de required/proteção são Tier 4 (autorização SE).
3. **Conjunto `shared ⇒ full`**: mudanças em lockfiles, toolchain, workflows, gate/policy e scripts compartilhados executam o pipeline completo, independentemente do path filter.
4. **Deploy só com prova de gate do mesmo SHA** (`needs`/artifact do gate), nunca por timing.
5. **Medir antes/depois**: duração por job, fila, taxa de flake, minutos por PR e por push em `dev`. Ganho sem medição é `[NV]`.

## Sequência recomendada por projeto

- **Fase A (segura, sem tocar no gate):** triggers (`pull_request` + `push` só `dev`/`main` + `merge_group`), concorrência cancelando só PRs, cache (rust-cache/Bun/ESLint), `CARGO_INCREMENTAL=0`, Postgres descartável em tmpfs, remover passos de build duplicados.
- **Fase B (muda semântica do gate; requer revisão):** job `changes` determinístico + jobs por domínio condicionais + **um** agregador required com o nome do contexto preservado; e2e fora do caminho crítico; nextest/consolidação das legs DB mantendo pisos.
- **Fase C (Tier 4):** merge queue, mudança de required checks/proteção, runners pagos.

## Canários de aceite

- PR docs-only: jobs pesados pulam, required continua verde de forma legítima (agregador).
- PR que toca lockfile/workflow: pipeline completo.
- Falha plantada: o required fica vermelho (não pode ser mascarado pelo path filter).
- Deploy: só dispara com gate verde do mesmo SHA.

## Referência

`specs/175-ci-cd-repaginacao/` (Fase A em flora), `.specify/assessments/ci-cd-repaginacao/` (assessment completo com fontes), `ROADMAP.md`/`OBJETIVO.md`.
