# Requirements-Quality Checklist: CI B2 — política de caminhos versionada e rede noturna (CI-177a)

**Purpose**: revisão da qualidade dos requisitos (FR/T, critérios de sucesso, delimitação e rotulagem de evidência), não verificação de implementação.
**Created**: 2026-12-08
**Feature**: `specs/177-ci-repaginacao-b2/spec.md` | `specs/177-ci-repaginacao-b2/plan.md` | decisão `.specify/assessments/177-ci-repaginacao-b2/decision.md`
**Review Ownership**: artefato de revisão de propriedade do revisor. Marcar `[x]` somente quando o revisor confirmar que o critério de qualidade de requisitos está satisfeito.
**Marker Semantics**: `[x]` = critério de qualidade revisado e satisfeito. **Não** significa implementação concluída. Todos os itens abaixo ficam `[ ]` até revisão independente.

## Completude

- [ ] CHK001 A spec nomeia o consumidor (autores de PR e mantenedores de CI) e o comportamento observável prometido a ele (FR-001…FR-005)?
- [ ] CHK002 Todo FR de FR-001 a FR-010 possui pelo menos um T correspondente em T-001…T-010, sem órfãos?
- [ ] CHK003 Os três canários exigidos pela instrução (docs-only, shared, vermelho plantado) aparecem na spec com status honesto e o terceiro é explicitamente ligado ao DEFER do agregador?
- [ ] CHK004 A baseline instrucional está registrada (p50 de PR e runner-min/PR) e os critérios de sucesso comparam-se a ela sem inventar números?
- [ ] CHK005 A execução noturna (item 5 da instrução) e a política `shared⇒full` versionada (item 2) estão ambas cobertas por FR/T?

## Consistência e não contradição

- [ ] CHK006 FR-004 (`if:` com `schedule`/`shared`/`unknown`) é compatível com FR-005 (docs-only pula) e FR-006 (required sem `if:`)?
- [ ] CHK007 O conjunto `shared` enumerado em FR-002 é idêntico ao arquivo `ci-path-policy.json` observado na worktree (10 caminhos) e ao filtro de `rust.yml`?
- [ ] CHK008 A spec e o `decision.md` concordam sobre o que fecha `CI-01a` e sobre o que fica como DEFER — não há alegação de que `CI-01` inteira foi fechada?
- [ ] CHK009 Não há requisito que peça alteração de contexto required, proteção, secrets, deploy, cache entre confianças ou seleção fina por teste como gate?
- [ ] CHK010 A afirmação de que o gate local "não substitui" `check_gate_integrity.py`/CI remoto (FR-009) é consistente com o `plan.md` e com o oráculo de gate do repo?

## Observabilidade e testabilidade

- [ ] CHK011 Cada T descreve uma observação concreta (saída do gate, presença de output/`if:`/`schedule`, canário) e não um teste vago?
- [ ] CHK012 Cada T está rotulado com [EV] ou [NV]; itens [NV] não são apresentados como verde?
- [ ] CHK013 A mutação temporária do gate de política (T-008) especifica as condições de falha esperadas (deriva `shared`, `unknown` ausente, required com `if:`, `paths:`, `schedule` ausente) e o exit 1?
- [ ] CHK014 A medição pós-merge (SC-005) define o que será medido e contra o que será comparado (8,75 min p50; 18,57 runner-min/PR), sem prometer redução numérica não medida?
- [ ] CHK015 Os critérios de sucesso SC-001…SC-005 são distinguíveis entre evidência local [EV] e evidência remota/canário [NV]?

## Delimitação e governança

- [ ] CHK016 A seção "Out of Scope (Tier 4 e demais itens)" cobre explicitamente agregador `if: always()`, nomes de contexto, proteção, secrets, deploy/promoção, cache entre confianças e seleção fina por teste sem replay shadow?
- [ ] CHK017 Cada item Tier 4 listado no `decision.md` traz motivo **e** gatilho, conforme a regra "DEFER documentado, nunca silencioso"?
- [ ] CHK018 A spec deixa claro que os quatro required checks e o oráculo de gate não foram alterados e que nenhum `paths:` foi introduzido em workflow de required check?
- [ ] CHK019 O rollback descrito no plano não depende de nenhuma ação Tier 4 (reverter PR/merge dos quatro arquivos)?

## Evidência e rastreabilidade

- [ ] CHK020 Toda afirmação numérica da spec/decision/problem vem de fonte citada (INBOX, `STATE.md` 2026-12-08, saída dos gates locais) e não de estimativa inventada?
- [ ] CHK021 A spec declara o estado "já implementado na worktree", impedindo leitura como pedido de reimplementação?
- [ ] CHK022 O plano liga cada arquivo alterado aos seus FR/T e distingue verificações executadas [EV] de pendentes [NV]?
- [ ] CHK023 A evidência remota (PR #687, checks no head, proteção, deploy) está marcada [NV] ou atribuída ao registro `gh api` de 2026-12-08, sem reivindicação de verificação ao vivo nesta sessão?
- [ ] CHK024 O veredito literal `Veredito: go` aparece no `decision.md`, com scorecard, handoff e DEFER, atendendo R1?

## Notes

- Itens `[ ]` aguardam revisão independente; o autor destes artefatos não se certifica como revisor.
- Fontes de evidência: `.specify/memory/INBOX-repaginacao-ci-cd-2026-12-08.md`; `.specify/memory/STATE.md` bloco 2026-12-08; saída de `python3 scripts/ci/check_ci_path_policy.py` (`PASS (7 checks)`, exit 0) e `python3 scripts/ci/check_deploy_workflows.py --self-test` (PASS), ambas em 2026-12-08; `git diff` dos workflows no worktree `177-ci-b2`.
- `check_gate_integrity.py`, canários, run noturno real, medição pós-merge e estado remoto ao vivo: [NV].
- Este checklist não é gate de implementação: `/speckit-implement` lê o estado das caixas, mas nenhuma caixa foi marcada aqui.
