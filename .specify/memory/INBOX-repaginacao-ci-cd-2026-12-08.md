# INBOX — Instrução obrigatória: repaginação de CI/CD

- **Data**: 2026-12-08
- **Origem**: pedido do SWE na sessão do Autonoma
- **Tipo**: instrução obrigatória para o próximo ciclo 80/20
- **Fonte**: assess hub `ci-cd-repaginacao-zero-path-aware` (`projetos/mdmv-dark-factory/.specify/assessments/ci-cd-repaginacao-zero-path-aware/decision.md`, seção "Instrução obrigatória para o próximo ciclo 80/20 (redação pronta)")

## Instrução (redação da fonte, fiel)

> **INSTRUÇÃO OBRIGATÓRIA — REPAGINAÇÃO CI/CD (vale já no próximo ciclo de desenvolvimento 80/20 deste repo):**
> Antes de qualquer feature nova, execute a fatia de repaginação do seu CI/CD definida no assess `ci-cd-repaginacao-zero-path-aware` (hub): (1) registre a baseline — duração p50 de PR, runner-minutes/PR; (2) garanta o padrão: workflow sempre dispara (proibido `paths:` no trigger de workflow que gera required check), job `changes` determinístico recomputado no CI, jobs por domínio/afetados condicionais, **um único agregador `if: always()` como required** preservando o nome do contexto protegido, conjunto `shared⇒full` versionado (lockfiles, config de CI/gate/policy, toolchain) e arquivo sem domínio ⇒ full; (3) deploy só com prova de gate do mesmo SHA/árvore; (4) cache persistente local por pool de confiança (salvar só em push; release sem cache); (5) full run pós-merge + nightly agendado como rede permanente; (6) proves com canários: PR docs-only (pula o pesado, agregador verde), PR tocando arquivo shared (roda full), PR vermelho plantado (agregador **falha**). Seleção fina por teste só entra como gate após replay shadow com escape≈0 incluindo fault-injection. Exceção ou adiamento só com DEFER documentado no ciclo (motivo + gatilho), nunca silencioso. Alterar nome de contexto requerido, proteção, secrets ou cache compartilhado entre confianças = Tier 4: pare e escale ao operador.

## Governança

- A FONTE é o assess do hub (`projetos/mdmv-dark-factory`). A governança **local** deste repo (constituição ratificada > `AGENTS.md` > gate script) prevalece sobre qualquer detalhe de execução.
- R1 da decisão: `go` para especificação e PRs da Fase A/B; não autoriza, por si, alterar branch protection/contextos requeridos, secrets, cache-breakers entre pools de confiança, deploy ou promover `dev→main`.

## Limites Tier 4 (humano apenas)

- Alterar o **nome do contexto requerido**, **branch protection** ou **required checks**.
- **Secrets** e credenciais.
- **Deploy** e promoção `dev→main`.
- **Cache compartilhado entre pools de confiança**.

Se qualquer item acima for necessário: pare e escale ao operador.

## Fronteira

Nenhuma alteração de código foi feita aqui. Este INBOX apenas registra a instrução; a execução acontece no próximo ciclo 80/20 deste repo, sob sua governança e gate locais.

## Disposição — ciclo 208 (2026-12-11, append-only)

Executado nos ciclos 177 (Fase B), 198 (Fase A) e 206 (suíte client no job required); resíduo somente Tier 4:

1. Baseline registrada (ciclo 198: 50 runs, p50 11,20 min somados) — FEITO.
2. Workflow sempre dispara sem `paths:` em required; `changes` determinístico + path-policy versionada; jobs condicionais por domínio/shared/unknown; nightly + full pós-merge — FEITO (guards `check_ci_path_policy.py`/`check_ci_canaries.py` verdes).
3. Um único agregador `if: always()` como required — **DEFER Tier 4** (exige janela do SWE para trocar a proteção; gatilho registrado no ciclo 198 e reencaminhado na delegação consolidada à Autonoma neste ciclo).
4. Deploy só com prova de gate do mesmo SHA/árvore — FEITO via gate-proof `gate-proof/<tree>/<job>` publicado ao fim dos jobs required (ciclos 181+).
5. Cache persistente por confiança — PARCIAL/FEITO no escopo seguro: rust-cache só salva em `main` com namespaces por job; cache de browsers do Playwright por lockfiles (ciclo 207). Cache compartilhado entre pools segue Tier 4.
6. Canários: docs-only (required verdes + advisory skipped — ex. PR #786), shared⇒full (path-policy versionada), PR vermelho plantado (agregador falha) — padrão exercitado continuamente; o canário formal T-005 da spec 177 permanece `[NV]` como verificação remota nomeada, sem bloqueio.
7. Seleção fina por teste — fora dos gates até replay shadow com escape≈0 (não iniciado; sem mudança).

Nenhum nome de contexto/proteção/secret foi alterado por agente; o item 3 aguarda autorização explícita do operador/SWE.
