# Evidence — 218 release prep automático no merge em main (2026-12-13)

Roadmap: `test-roadmap.md`. Venue: shell local, cog 7.0.0 (binário oficial x86_64-musl), árvore real. Nenhuma tag foi empurrada (`git ls-remote --tags github` vazio antes e depois).

| Step | Observed | Result |
|---|---|---|
| 1 bootstrap sem tag (HEAD dev) | `CURRENT=0.39.0 LAST_TAG=none SUGGESTED=0.39.0 MODE=bootstrap CHECK=SKIPPED`, changelog 5956 linhas rc=0 (stderr 18356 linhas de legado preservado em arquivo) | PASS |
| 2a com-tag, tag ANOTADA em ancestral da `main` (worktree github/main, tag v0.39.0@4730f5ac) | `SUGGESTED=v0.40.0 MODE=tagged CHECK=PASS`, cog check: `No errored commits`, changelog restrito 133 linhas | PASS |
| 2b idem, tag LEVE | `cog bump --auto --dry-run` → `v0.40.0`; check `No errored commits` | PASS |
| 2c experimento corrigido: tag em commit de `main` não-ancestral vista do HEAD `dev` | `SUGGESTED=v0.1.0`, check `unable to get any tag` — causa: cog só enxerga tags alcançáveis do HEAD; produção roda na `main` (ver converge.md) | registrado |
| fix normalização | saída do cog é `v`-prefixada; passo aplica `sed 's/^v//'` (summary não duplica o prefixo) | PASS |
| 3 YAML + bash | parseia (PyYAML), gatilhos `['push','workflow_dispatch']`, `bash -n` OK | PASS |
| 4 superfície | 0 ocorrências de secrets de deploy no arquivo; nenhum push/tag/release no workflow (leitura do diff) | PASS |
| 5 validadores | `deploy-workflows: PASS` + self-test PASS; `ci-path-policy: PASS (10 checks)`; canaries self-test mutações detectadas; `gate-integrity: PASS` (15 legs/170) | PASS |

`[NV]` Instalação do cog via `taiki-e/install-action` (`cocogitto@7.0.0`) no runner — primeiro dispatch prova ou falha ruidosamente (fallback documentado no analyze). `[NV]` Gatilho real em merge futuro na `main` e CI remoto/ACR do PR (tríade).

## Errata pós-ACR r1 (2026-12-13, append-only)

- (a) A tabela acima registra `SUGGESTED=v0.40.0` (representação pré-fix); o passo atual grava a versão pura `0.40.0` (normalização `sed` + guarda semver). Semântica idêntica, representação corrigida.
- (b) `CURRENT=0.39.0` do passo 1 era a árvore pré-merge do bump #895; a base atual é `0.40.0` (bootstrap re-simulado sugerindo `0.40.0`).
- (c) O artefato tem 4+ arquivos (suggested-version, CHANGELOG-draft, cog-changelog.err, cog-check.log, + cog-bump.out/err, check-result, invalid-result na versão endurecida) — o "3 arquivos" do validate.md era subcontagem.
- (d) A prova local do cog executou o binário oficial baixado manualmente, não o install-action — que a ACR r1 provou não ter manifest do cocogitto (404 no SHA pinado). Instalação substituída por URL pinada + sha256 (executada local ponta-a-ponta: OK).
- (e) O ensaio por `workflow_dispatch` exige o workflow na branch default (`main`) com `ref == refs/heads/main`; merge em `dev` sozinho não habilita o ensaio — a prova local acima permanece a evidência pré-promoção.
- Novos casos `[EV]` pós-correção: no-releasable (tag no HEAD → modo nomeado, sugerida = Cargo, gate verde), anomalia tag>Cargo (gate rc=1 com `::error::` nomeado, artefato antes do vermelho), comparação explícita eq/lt/gt sobre a tag alcançável (`git describe`).
