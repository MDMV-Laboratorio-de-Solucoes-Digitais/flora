# Idea Intake: repaginação de CI/CD — Fase B2 (CI-177a)

- **Slug**: 177-ci-repaginacao-b2
- **Created**: 2026-12-08
- **Source**: `.specify/memory/INBOX-repaginacao-ci-cd-2026-12-08.md` (instrução obrigatória; fonte declarada no INBOX: assess hub `ci-cd-repaginacao-zero-path-aware`, `projetos/mdmv-dark-factory/.specify/assessments/ci-cd-repaginacao-zero-path-aware/decision.md`, seção "Instrução obrigatória para o próximo ciclo 80/20 (redação pronta)")
- **Type**: cost-saving (com componente de improvement em confiabilidade do sinal de CI)

> Nota de escopo do intake: registro fiel da instrução recebida, sem juízo de valor, sem solução e sem numerais acrescentados. A fonte hub não foi buscada nesta etapa; o INBOX local é o registro usado. Nenhuma URL externa foi buscada; nenhum segredo foi lido ou reproduzido.

## Idea (as captured)

Transcrição literal do bloco "Instrução (redação da fonte, fiel)" do INBOX:

> **INSTRUÇÃO OBRIGATÓRIA — REPAGINAÇÃO CI/CD (vale já no próximo ciclo de desenvolvimento 80/20 deste repo):**
> Antes de qualquer feature nova, execute a fatia de repaginação do seu CI/CD definida no assess `ci-cd-repaginacao-zero-path-aware` (hub): (1) registre a baseline — duração p50 de PR, runner-minutes/PR; (2) garanta o padrão: workflow sempre dispara (proibido `paths:` no trigger de workflow que gera required check), job `changes` determinístico recomputado no CI, jobs por domínio/afetados condicionais, **um único agregador `if: always()` como required** preservando o nome do contexto protegido, conjunto `shared⇒full` versionado (lockfiles, config de CI/gate/policy, toolchain) e arquivo sem domínio ⇒ full; (3) deploy só com prova de gate do mesmo SHA/árvore; (4) cache persistente local por pool de confiança (salvar só em push; release sem cache); (5) full run pós-merge + nightly agendado como rede permanente; (6) proves com canários: PR docs-only (pula o pesado, agregador verde), PR tocando arquivo shared (roda full), PR vermelho plantado (agregador **falha**). Seleção fina por teste só entra como gate após replay shadow com escape≈0 incluindo fault-injection. Exceção ou adiamento só com DEFER documentado no ciclo (motivo + gatilho), nunca silencioso. Alterar nome de contexto requerido, proteção, secrets ou cache compartilhado entre confianças = Tier 4: pare e escale ao operador.

Transcrição literal das seções de governança e limites do INBOX:

> - A FONTE é o assess do hub (`projetos/mdmv-dark-factory`). A governança **local** deste repo (constituição ratificada > `AGENTS.md` > gate script) prevalece sobre qualquer detalhe de execução.
> - R1 da decisão: `go` para especificação e PRs da Fase A/B; não autoriza, por si, alterar branch protection/contextos requeridos, secrets, cache-breakers entre pools de confiança, deploy ou promover `dev→main`.

> - Alterar o **nome do contexto requerido**, **branch protection** ou **required checks**.
> - **Secrets** e credenciais.
> - **Deploy** e promoção `dev→main`.
> - **Cache compartilhado entre pools de confiança**.

> Se qualquer item acima for necessário: pare e escale ao operador.

> Nenhuma alteração de código foi feita aqui. Este INBOX apenas registra a instrução; a execução acontece no próximo ciclo 80/20 deste repo, sob sua governança e gate locais.

## Restated

A instrução pede que o próximo ciclo 80/20 do Flora meça o custo atual do CI e ajuste como os jobs são selecionados por PR, preservando os checks obrigatórios, com provas canárias e com rede de execução completa periódica. Define também limites: itens de proteção, contexto requerido, secrets, deploy e cache entre confianças exigem operador humano; qualquer adiamento deve ser registrado com motivo e gatilho.

## Origin & Context

- **Raised by**: pedido do SWE na sessão do Autonoma, registrado no INBOX obrigatório `.specify/memory/INBOX-repaginacao-ci-cd-2026-12-08.md` em 2026-12-08.
- **Trigger**: instrução obrigatória a valer "já no próximo ciclo de desenvolvimento 80/20 deste repo"; concentração das fases A/B do assess de repaginação de CI/CD do hub.
- **Contexto local registrado no INBOX**: execução sob a governança do repo (constituição ratificada > `AGENTS.md` > gate script), sem alteração de código por parte do INBOX.

## First-Glance Unknowns

- [NEEDS CLARIFICATION: qual é a baseline local de duração p50 por PR e de runner-minutes/PR?]
- [NEEDS CLARIFICATION: quais superfícies da instrução cabem na governança local e quais dependem de operador (Tier 4)?]
- [NEEDS CLARIFICATION: como provar, com canários, o comportamento de PR docs-only, PR com arquivo shared e PR vermelho plantado?]
- [NEEDS CLARIFICATION: o que já existe no checkout sobre gating de jobs advisory e sobre agregador `if: always()`?]
- [NEEDS CLARIFICATION: qual critério autoriza seleção fina por teste como gate (replay shadow com escape≈0 e fault-injection)?]
