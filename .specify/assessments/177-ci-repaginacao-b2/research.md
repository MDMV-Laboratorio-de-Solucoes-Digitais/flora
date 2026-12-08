# Idea Research: repaginação de CI/CD — Fase B2 (CI-177a)

- **Slug**: 177-ci-repaginacao-b2
- **Created**: 2026-12-08
- **Evidence confidence (overall)**: high para baseline e estado do worktree; medium para efeito em CI remoto (não medido). [EV] = observado nesta data; [NV] = não validado ao vivo; [INF] = inferência.

## Users & Demand

- Consumidor nomeado na decisão do Bloco 5: **autores de PR e mantenedores de CI do Flora**; comportamento observável esperado: PR tocando arquivo `shared` executa os jobs advisory em vez de pulá-los, arquivo sem domínio também executa, e execução noturna completa passa a existir — [source: `.specify/memory/STATE.md`, bloco 2026-12-08, "Bloco 5"] (confidence: high, cited).
- A instrução exige provas com canários (docs-only, shared, vermelho plantado); nenhum canário foi executado neste worktree — [NV] (confidence: high para a ausência, cited no INBOX e no estado do worktree).
- Demanda não veio de ticket de usuário final nem de suporte; é demanda de infraestrutura/governança registrada pelo SWE — [source: INBOX 2026-12-08] (confidence: high, cited).

## Prior Art

- Ciclo 176 (`176-ci-advisory-gating`) já condicionava `e2e-browser` a `ui` e `supply-chain-vet` a `deps`, com os 4 required intactos; é a fase A/B1 desta mesma repaginação — [source: `.specify/assessments/176-ci-advisory-gating/{decision,research}.md`, `specs/176-ci-advisory-gating/{spec,plan}.md`, presentes no worktree] (confidence: high, cited).
- O INBOX e a decisão do Bloco 5 tratam o restante da instrução (agregador único, deploy com prova de gate, cache por pool, seleção fina) como partes que dependem de operador ou de replay shadow — [source: INBOX; `.specify/memory/STATE.md` Bloco 5] (confidence: high, cited).
- Não há evidência no worktree de que um agregador `if: always()` com nome de contexto preservado já exista; a baseline registra explicitamente "não há agregador `if: always()`" — [source: `.specify/memory/STATE.md`, "Baseline de CI medido neste ciclo"] (confidence: high, cited).

## Market & Context

- Alternativa atual: jobs advisory condicionados apenas a `ui`/`deps`, sem rede noturna e sem conjunto `shared` versionado; custo medido abaixo — [source: `.specify/memory/STATE.md`; `git diff` dos workflows no worktree] (confidence: high, cited).
- Custo de não agir: manter a baseline medida e manter `CI-01a` aberta; a decisão do Bloco 5 atribui `fechamento=4` justamente por fechar `CI-01a` e mudar a prioridade do restante de `CI-01` — [source: `.specify/memory/STATE.md` Bloco 5] (confidence: high, cited).
- A instrução exige que qualquer exceção/adiamento seja registrada com motivo e gatilho, nunca silenciosa — [source: INBOX] (confidence: high, cited).

## Data & Constraints

### Baseline medida [EV]

Fonte: `.specify/memory/STATE.md`, bloco 2026-12-08 (registro de consulta `gh api` feita naquele ciclo). Não remedi nesta sessão.

- PR #687 mesclado em `dev` às 2026-12-08T15:05:08Z, merge commit `dceaa4663de644d8bf80017f5db85fe777e746da`, head `4c8b9b0eb596ca22f58d11c0ddd159bcc5834edf` com `frontend-build`/`rust-build`/`db-tests`/`dependency-review` `completed/success` [EV].
- 100 workflow runs de `pull_request` (50 SHAs, 24 PRs mapeados), janela 2026-12-06T22:55:02Z → 2026-12-08T15:04:35Z [EV].
- p50 duração do CI por PR: **8,75 min** (n=50) / **9,02 min** (n=24); runner-min por PR: média **18,57** (p50 19,50) [EV].
- p50 por job: `e2e-browser` 8,68 · `rust-build` 4,90 · `db-tests` 4,57 · `frontend-build` 0,80 min [EV].
- `changes` apareceu em 6/50 execuções; não há agregador `if: always()`; não há baseline para o padrão novo; `pull_requests[]` vazio nos runs (mapeamento via `/commits/{sha}/pulls`) [EV].

### Decisão de seleção do Bloco 5 [EV]

- Critério `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador 3125; candidato `CI-177a` com 4 × 5 × 4 × 3 × 4 = **960/3125** — [source: `.specify/memory/STATE.md` Bloco 5] [EV].
- DoDo registrado: `CI-01a` fechado com shared versionado + unknown⇒full + nightly, sem tocar required/protection/secrets/deploy/cache; itens Tier 4 com DEFER documentado (motivo: exigem operador; gatilho: autorização explícita do SWE) [EV].

### Já implementado no worktree [EV — `git status`/`git diff` nesta data; mudanças posteriormente consolidadas no commit `f153bd8a9` (`ci(177): shared versionado, fallback unknown e nightly full`), nada reimplementado nesta tarefa]

- `scripts/ci/ci-path-policy.json`: `"version": 1`, conjunto `shared` com 10 entradas (`Cargo.toml`, `Cargo.lock`, `deny.toml`, `supply-chain/**`, `.github/workflows/**`, `scripts/ci/**`, `.specify/memory/constitution.md`, `docs/governance/**`, `Dockerfile`, `docker-compose.yml`), conjunto `docs` e `unknown_policy` declarando arquivo sem domínio ⇒ full.
- `scripts/ci/check_ci_path_policy.py`: gate stdlib/ determinístico; valida versão, espelhamento `shared`, fallback `unknown`, `if:` dos jobs advisory, `if:`/`continue-on-error` dos required, ausência de `paths:` no trigger e presença de `schedule` nos dois workflows.
- `.github/workflows/rust.yml` (+50/−2): `changes` passa a expor `shared` e `unknown`; filtros `shared`, `docs` e `unknown` (este último com `**` e negações dos domínios declarados); `supply-chain-vet` e `e2e-browser` ganham `github.event_name == 'schedule' || … || shared || unknown`; `schedule` com cron `'17 3 * * *'`.
- `.github/workflows/ci.yml` (+3): `schedule` com o mesmo cron `'17 3 * * *'`.
- Comando de prova local executado nesta data: `python3 scripts/ci/check_ci_path_policy.py` → `ci-path-policy: PASS (7 checks)`, exit 0 [EV]; `python3 scripts/ci/check_deploy_workflows.py --self-test` → `deploy-workflow-self-test: PASS`, exit 0 [EV].
- `python3 scripts/ci/check_gate_integrity.py`: **não executado nesta tarefa** [NV] (o comando de prova está registrado no Bloco 5; execução fica para o responsável pelo ciclo).
- Parse YAML dos dois workflows: não executado com parser externo; o gate local usa extração por indentação/regex [EV]; validação por parser completo [NV].

## Evidence Against the Idea

- A baseline cobre apenas a janela 2026-12-06→08 (dois dias, 50 SHAs) e o próprio registro observa que **não há baseline para o padrão novo**; atribuir redução de p50/runner-min ao change seria inferência, não evidência — [source: `.specify/memory/STATE.md`] [EV].
- `changes` apareceu em apenas 6/50 execuções antes da mudança; não há medição posterior do filtro `unknown` nem dos filtros `shared`/`docs`, então o ganho líquido é [NV] — [source: `.specify/memory/STATE.md`] [EV].
- Nenhum dos três canários foi executado: docs-only (pula pesado), shared (roda full) e vermelho plantado (agregador falha) — o último sequer tem agregador implementado nesta fatia, por ser Tier 4 — [source: INBOX; estado do worktree] [NV].
- O gate `check_ci_path_policy.py` usa leitura por indentação/regex em vez de parser YAML completo; uma formatação diferente do workflow pode gerar falso negativo/positivo — [source: leitura do script no worktree] [EV]; risco [INF].
- O filtro `unknown` é uma lista longa de negações; novos domínios de código podem cair fora dela e mudar o comportamento sem revisão do policy file — [source: `rust.yml` no worktree] [EV]; risco [INF].
- Os dois workflows agendam o mesmo cron `'17 3 * * *'`; pode haver sobreposição de execuções noturnas — [source: `git diff` dos workflows] [EV]; impacto em runner-min [NV].
- Jobs advisory são `continue-on-error: true` e advisory; pular ou executar não altera os 4 required, então o benefício é de custo/sinal, não de velocidade de merge de check obrigatório — [source: `rust.yml`; `specs/176-ci-advisory-gating/spec.md`] (confidence: high, cited).
- A instrução completa não foi entregue: agregador único `if: always()`, prova de gate para deploy, cache por pool de confiança e seleção fina por teste com replay shadow permanecem fora desta fatia; tratar `CI-01` como fechado seria overclaim — [source: INBOX; STATE Bloco 5] [EV].

## Gaps & Open Questions

- [NEEDS CLARIFICATION: executar os canários docs-only / shared / vermelho plantado e registrar os resultados ao vivo — [NV]].
- [NEEDS CLARIFICATION: validar em CI remoto que `schedule` dispara os jobs advisory apesar de `changes.outputs` e que os required ficam verdes no head exato — [NV]].
- [NEEDS CLARIFICATION: medir p50 e runner-min/PR após o merge para comparar com 8,75 min e 18,57 runner-min — [NV]].
- [NEEDS CLARIFICATION: executar `check_gate_integrity.py` e parse YAML completo no head do PR — [NV]].
- [NEEDS CLARIFICATION: ratificar os DEFER de Tier 4 e o replay shadow antes de propor seleção fina por teste como gate].
- [NEEDS CLARIFICATION: estado de branch protection, aprovações e deploy ao vivo — [NV], reconsultar antes de qualquer merge/promoção].

## Sources

- `.specify/memory/INBOX-repaginacao-ci-cd-2026-12-08.md` — origem da instrução obrigatória e dos limites Tier 4 (arquivo local; sem URL externa buscada).
- `.specify/memory/STATE.md`, bloco 2026-12-08 — baseline, Bloco 5, consumidor, DoDo, comando de prova (registro local de consultas `gh api` feitas em 2026-12-08; não refeitas ao vivo nesta tarefa).
- `git diff -- .github/workflows/rust.yml .github/workflows/ci.yml` no worktree `177-ci-b2` — mudanças já implementadas [EV 2026-12-08], consolidadas no commit `f153bd8a9`.
- `scripts/ci/ci-path-policy.json` e `scripts/ci/check_ci_path_policy.py` no worktree — política versionada e gate local [EV 2026-12-08].
- Saída de `python3 scripts/ci/check_ci_path_policy.py` e `python3 scripts/ci/check_deploy_workflows.py --self-test` nesta data [EV].
- `.specify/assessments/176-ci-advisory-gating/` e `specs/176-ci-advisory-gating/` — prior art da Fase A/B1 no próprio repo.
