# Release - 177 CI B2 (CI-177a)

**Data**: 2026-12-08 | **HEAD local**: `f153bd8a9f60cb84d2456fc619ac1fd1d4ab5b84` [EV]
**SemVer proposto**: **patch `0.37.3`** (sucessor de `0.37.2`, ciclo 176 — `decision.md` do ciclo 177 autoriza apenas a fatia `CI-177a`).

> **Human-gated**: bump de versão nos seis manifestos, tag `v0.37.3`, publicação de release, promoção `dev→main` e deploy são decisões humanas/SE. Nenhuma foi executada; PR, checks remotos e merge desta fatia permanecem `[NV]`.

## Changelog (FR/T)

- `shared` versionado em `scripts/ci/ci-path-policy.json` e espelhado no filtro de `rust.yml`; gate local detecta divergência — FR-002/FR-008, T-002/T-008 [EV].
- Job `changes` publica `shared` e `unknown`; jobs advisory `e2e-browser` e `supply-chain-vet` passam a considerar `schedule`, domínio original, `shared` e `unknown`, com fallback fail-open para execução completa — FR-001/FR-003/FR-004, T-001/T-003/T-004 [EV; comportamento remoto `[NV]`].
- PR docs-only continua pulando os jobs advisory; os quatro required não ganham `if:`/`continue-on-error` e nenhum workflow de required check usa `paths:` no trigger — FR-005/FR-006, T-005/T-006 [EV local; canário `[NV]`].
- Execução noturna completa (`cron '17 3 * * *'`) em `rust.yml` e `ci.yml` como rede permanente — FR-007, T-007 [EV estático; run real `[NV]`].
- Política auditável com stdlib Python, complementar ao oráculo `check_gate_integrity.py` — FR-009, T-009 [EV local].
- Nenhuma superfície Tier 4 alterada; agregador `if: always()`, nomes de contexto/required/protection, secrets, deploy/promoção, cache entre confianças e seleção fina por teste seguem com **DEFER documentado** (motivo + gatilho) em `decision.md` — FR-010, T-010 [EV].

Baseline registrada: p50 8,75 min/PR e 18,57 runner-min/PR [EV: `STATE.md`]; ganho pós-merge não medido `[NV]` (SC-005).

## Rollback

Reverter o commit `f153bd8a9…` (ou o PR que o contiver) em `dev`, restaurando os quatro arquivos da fatia; reexecutar `check_ci_path_policy.py`, `check_gate_integrity.py` e `check_deploy_workflows.py --self-test`. Não alterar branch protection, required checks, secrets, deploy nem cache durante o rollback.

## Comunicação

Mensagem proposta para o PR/canal de dev (PT-BR):

>CI B2 (`CI-177a`): `shared` versionado e fallback `unknown ⇒ full` nos jobs advisory, com execução noturna nos dois workflows. Required checks, pisos, proteção, secrets, deploy e cache intactos. Gates locais PASS; canários e CI remota ainda `[NV]` — medir após o merge.

Não enviar anúncio externo, tag, release ou comunicação de produção sem autorização humana. Aprovação R4 em `.specify/validations/177-ci-repaginacao-b2/validate.md` é parecer local, não autorização de publicação.

## Links

- Spec/plan/checklist/tasks/analyze/converge: `specs/177-ci-repaginacao-b2/`.
- Decisão e DEFER: `.specify/assessments/177-ci-repaginacao-b2/decision.md`.
- Roteiro, evidência e R4: `.specify/validations/177-ci-repaginacao-b2/`.
- Referências: FR-001…FR-010 / T-001…T-010 / SC-001…SC-005. Nenhuma issue foi criada por esta fatia.
