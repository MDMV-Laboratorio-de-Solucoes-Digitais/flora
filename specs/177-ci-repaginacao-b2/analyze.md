# Analyze - 177 CI B2 (CI-177a)

**Data**: 2026-12-08 | **Tipo**: análise read-only (coverage, riscos e lacunas); nenhum código novo foi escrito nesta etapa.
**Fontes**: `spec.md`, `plan.md`, `checklist.md`, `decision.md`, quatro arquivos da fatia (`ci-path-policy.json`, `check_ci_path_policy.py`, `rust.yml`, `ci.yml`), `STATE.md` (bloco 2026-12-08) e saídas dos gates locais.
**HEAD local**: `f153bd8a9f60cb84d2456fc619ac1fd1d4ab5b84` [EV].

## Cobertura FR → T → artefatos

| FR | T | Artefato de implementação | Verificação local | Estado remoto |
|---|---|---|---|---|
| FR-001 (outputs `ui`/`deps`/`shared`/`unknown`) | T-001 | `rust.yml` bloco `outputs` | inspeção + gate [EV] | recomputação no CI `[NV]` |
| FR-002 (`shared` versionado e espelhado) | T-002 | `ci-path-policy.json` + filtro `shared` de `rust.yml` | `shared set mirrored in rust.yml (10 paths)` [EV] | — |
| FR-003 (`unknown ⇒ full`, 23 padrões) | T-003 | filtro `unknown` de `rust.yml` | `unknown fallback present (23 patterns)` [EV] | comportamento das negações no `dorny` `[NV]` |
| FR-004 (`if:` advisory com schedule/original/shared/unknown) | T-004 | `if:` de `e2e-browser` e `supply-chain-vet` | inspeção + `advisory jobs consider shared and unknown` [EV] | canário `shared` `[NV]` |
| FR-005 (docs-only pula advisory) | T-005 | filtros `docs` + `if:` | estática consistente [EV] | canário docs-only `[NV]` |
| FR-006 (required sem `if:`/continue-on-error; sem `paths:`) | T-006 | `check_ci_path_policy.py`, `check_gate_integrity.py` | `PASS` (13 legs / 129) [EV] | head do PR `[NV]` |
| FR-007 (schedule nos dois workflows) | T-007 | `schedule` em `rust.yml` e `ci.yml` | `nightly full run present in both workflows` [EV] | run noturno real `[NV]` |
| FR-008 (gate fail-closed em deriva) | T-008 | `check_ci_path_policy.py` | `PASS (7 checks)` + 5 mutações em cópia temporária com exit 1 [EV] | — |
| FR-009 (stdlib, não substitui oráculo) | T-009 | imports do gate + oráculos de gate/deploy | `PASS` nos três gates locais [EV] | head do PR `[NV]` |
| FR-010 (Tier 4 intacto e DEFER documentado) | T-010 | `git diff` + tabela DEFER em `decision.md` | inspeção [EV] | canário vermelho plantado `[NV/DEFER]` |

SC-001→FR/T e DoD (`STATE.md`); SC-002→T-002/T-006/T-008/T-009; SC-003→T-006/T-009 (remoto `[NV]`); SC-004→T-005/T-010 (`[NV]`); SC-005→baseline 8,75 min / 18,57 runner-min/PR [EV], resultado pós-merge `[NV]`. Nenhum FR ou T órfão; nenhum T sem FR.

## Riscos e mitigadores

1. **Deriva política ↔ workflow** (shared versionado em dois lugares): mitigada por `check_ci_path_policy.py`; mutação `shared` em cópia temporária → exit 1 [EV].
2. **Fallback `unknown` dependente de negações**: se novo domínio não for excluído, o comportamento é conservador (advisory roda); o risco inverso (exclusão sem domínio declarado → skip) não é integralmente verificado pelo gate, que só exige que o primeiro padrão seja `**` [EV]. Mitigação: nightly; comportamento real das negações `[NV]`.
3. **Gate usa regex/indentação, não parser YAML completo**: parse com PyYAML executado [EV] e cinco mutações detectadas [EV]; ainda é uma limitação de robustez, não um bloqueio desta fatia.
4. **Cron idêntico nos dois workflows** (`17 3 * * *`): possível sobreposição/custo; impacto `[NV]`.
5. **Falha do `dorny/paths-filter`**: advisory perde o sinal de domínio; `unknown` + nightly são mitigação projetada, comportamento remoto `[NV]`.
6. **`dependency-review` PR-only**: `if: github.event_name == 'pull_request'` é preexistente e preservado [EV]; em `push`/`merge_group`/`schedule` o check é pulado — risco pré-existente `[INF]`, fora do escopo.
7. **Canário vermelho plantado depende de agregador `if: always()` como required**: agregador único é Tier 4 e está DEFER em `decision.md`; não há job agregador neste checkout [EV]. Nas provas remote, "agregador verde/falha" deve ser lido como o **conjunto dos quatro required checks**, não como um job único existente.

## Lacunas / carried-forward

- `spec.md`/`plan.md` registraram `check_gate_integrity.py` e parse YAML como `[NV]` no momento da escrita; ambos foram executados nesta análise e estão `[EV]` em `evidence.md`. Correção registrada como nova entrada, sem reescrever a spec.
- `FR-008` fala em "sete condições de deriva listadas em T-008", mas T-008 enumera cinco mutações; o gate tem sete **checks** positivos. Divergência documental menor; recomenda-se alinhar na próxima edição da spec (fora do escopo destes sete artefatos).
- O gate não compara o conjunto `docs` da política com o filtro `docs` do workflow; deriva nesse conjunto não é detectada localmente [EV: leitura do script]. Risco baixo (não enfraquece required); carried-forward.
- `checklist.md` permanece com todas as caixas `[ ]` por exigir revisão independente; não é gate de implementação.
- Canários docs-only/shared/vermelho-plantado, run noturno real, medição pós-merge e todos os estados remotos (PR, checks, proteção, deploy) permanecem `[NV]`.
- Tier 4 segue **DEFER documentado** (motivo + gatilho) em `decision.md`: agregador, nomes de contexto/required/protection, secrets, deploy/promoção, cache entre confianças e seleção fina sem replay shadow. Nada foi alterado silenciosamente.

**Conclusão**: cobertura completa FR↔T↔artefatos; 0 contradições bloqueantes; 0 clarificações novas. Aprovação R4 é possível no escopo local; a fatia remota permanece não validada até canários/PR ao vivo.
