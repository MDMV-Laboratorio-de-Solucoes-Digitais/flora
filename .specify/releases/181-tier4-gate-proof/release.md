# Release - 181 Tier 4, fatia 1 (T4-181a)

**Data**: 2026-12-08 · **HEAD local (base)**: `c75e413071b3bddf50d28856bf3f626bfdc270b1` [EV]
**SemVer proposto**: **patch `0.37.4`** (sucessor do proposto `0.37.3` do ciclo 177; o bump real nos seis manifestos, tag e publicação são decisão humana/SE).

> **Human-gated**: PR, required checks no head exato, ACR independente, merge em `dev`, promoção `dev→main`, deploy, tag/release e mudanças de protection/secret não foram executados. Estado remoto/CI/deploy: `[NV]`.

## Changelog (T4-181a)

- Cada required job (`frontend-build`, `rust-build`, `db-tests`, `dependency-review`) publica, como último passo e somente após sucesso, o status não-required `gate-proof/<tree>/<job>` no `GITHUB_SHA` exato, com `statuses: write`; PR de fork recebe `::notice::` e não publica (token somente-leitura). [EV estático; publicação ao vivo `[NV]`]
- Novo `scripts/ci/check_gate_proof.py` (stdlib): exige checkout com história completa, deriva a árvore de `GITHUB_SHA`, valida HEAD == SHA, lê statuses combinados e check-runs via `gh api`, exige prova `success` para os jobs aplicáveis ao evento (`dependency-review` N/A em push/manual) e check-run `completed/success` com `head_sha == github.sha`; falha em divergência de SHA/tree, prova ausente e verificação depois do login/build/webhook. Self-test offline: `PASS`. [EV]
- Os quatro deploy workflows (`docker-staging`, `docker-staging-web`, `docker-frontend`, `docker-production-api`) executam o verificador antes de login/build/webhook, com `checks: read` e `fetch-depth: 0`; gatilhos, branches, tags, webhooks, `cancel-in-progress: false` e `workflow_dispatch` permanecem intactos; nenhum `workflow_run`. [EV estático]
- `scripts/ci/check_deploy_workflows.py` passa a exigir a linha canônica do verificador e a ordenação antes de login/build/webhook; self-test mantém as 15 mutações anteriores e acrescenta seis, incluindo as quatro nomeadas no plano (prova removida, prova depois do login, SHA trocado, tree divergente aceito). `deploy-workflows: PASS`, `self-test: PASS`. [EV]
- Oráculo de merge `check_gate_integrity.py` (`PASS`: 4 required, 13 legs / 132) e política de caminhos `check_ci_path_policy.py` (`PASS`, 10 checks) permanecem verdes; filtros `shared`/`unknown`, `schedule`, contextos required e proteção não foram alterados. [EV]

Fora desta fatia, sem implementação: agregador `if: always()`, pools de cache entre confianças, mudança de protection/contextos required, secrets novos, deploy real e promoção `dev→main`.

## Rollback

Reverter o commit/PR dos sete arquivos em `dev`, restaurando os quatro workflows de deploy, `ci.yml`, `rust.yml` e `scripts/ci/check_deploy_workflows.py`, e removendo `scripts/ci/check_gate_proof.py`; reexecutar os gates locais (`check_gate_proof.py --self-test`, `check_deploy_workflows.py`, `--self-test`, `check_gate_integrity.py`, `check_ci_path_policy.py` e parse YAML). Não alterar protection, required, secrets, deploy nem cache durante o rollback.

## Comunicação

Mensagem proposta para o canal de dev (PT-BR):

>CI Tier 4, fatia 1 (`T4-181a`): os required checks passam a publicar prova `gate-proof/<tree>/<job>` no mesmo SHA; os quatro deploys verificam a prova antes de login/build/webhook e falham fechado se ela faltar ou divergir. Gates locais PASS; CI remota, statuses reais e deploy seguem `[NV]` até execução ao vivo. Agregador, cache, proteção, secrets e deploy real ficam para fatias seguintes.

Não anunciar externamente, criar tag/release nem comunicar produção sem autorização humana. O parecer R4 em `.specify/validations/181-tier4-gate-proof/validate.md` é local e não autoriza publicação.

## Links

- DoD: topo de `.specify/memory/STATE.md` (ciclo 181, bloco 5).
- Roteiro, evidência e R4: `.specify/validations/181-tier4-gate-proof/`.
- Implementação: `.github/workflows/{ci,rust,docker-staging,docker-staging-web,docker-frontend,docker-production-api}.yml`, `scripts/ci/check_gate_proof.py`, `scripts/ci/check_deploy_workflows.py`.
