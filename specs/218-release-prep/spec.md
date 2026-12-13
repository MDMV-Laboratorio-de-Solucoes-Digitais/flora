# Spec 218 — release prep automático no merge em main

Assessment: `.specify/assessments/218-auto-release-main/` (decision `Verdict: go`, rota curta; R1 satisfeito pelo disparo do operador em 2026-12-13).
Tooling facts `[EV]` (2026-12-13): cog 7.0.0 local — `cog bump --auto --dry-run` imprime a próxima versão; `cog check -l -i` exige tag existente; `cog changelog` sai rc=0 com erros de commits legados/merge em stderr; sem tag, bump dry-run sugere `0.1.0` (ignora a versão Cargo) — o bootstrap é caso próprio tratado na FR-003.

## Objetivo
A cada merge em `main`, produzir automaticamente um rascunho revisável de release — próxima versão sugerida + changelog do lote desde a última tag — sem pousar commit em `main`, sem segredo novo e sem tocar o pipeline de tag existente. Liberar continua ato humano único (bump se necessário + tag).

## Requisitos
- FR-001: workflow `.github/workflows/release-prep.yml` dispara em `push` para `main` (merge de promoção) e em `workflow_dispatch` manual (prova sob demanda); nenhum outro gatilho. `permissions: contents: read`, `timeout-minutes ≤ 10`, concurrency de grupo único sem cancelamento.
- FR-002: cog instalado pinado e checksummed via `taiki-e/install-action` SHA-pinado (mesmo padrão do `release.yml`), `cocogitto@7.0.0`, `fallback: none`, `checksum: true`. *(Mecanismo substituído pós-ACR r1 — ver converge.md: aquele action não tem manifest do cocogitto no SHA pinado `[EV]`; vale download pinado por URL do asset oficial + `sha256sum -c`, mesma garantia.)*
- FR-003: derivação determinística da versão sugerida a partir das duas fontes já existentes: versão atual = `workspace.package.version` de `Cargo.toml` (fonte única); última tag = maior `vX.Y.Z` casando `^v[0-9]+\.[0-9]+\.[0-9]+$`. Regras: (a) sem tag → sugerida `v<versão Cargo>` (bootstrap: publicar a versão promovida); (b) tag == `v<Cargo>` → `cog bump --auto --dry-run` (próxima sobre o lote); (c) tag < Cargo → `v<Cargo>` (versão já bumpada aguardando tag). Nenhuma tag/commit é criado pelo workflow.
- FR-004: changelog do lote gerado por `cog changelog` no intervalo última-tag..HEAD (ou histórico completo no bootstrap), template `remote` (github.com, owner/repo do projeto), salvo como arquivo do artefato; stderr do cog preservado em arquivo separado do artefato (ruído de legado/merge é evidência, não falha).
- FR-005: validação CC com `cog check --from-latest-tag --ignore-merge-commits` nos runs com tag; no bootstrap (sem tag) o passo registra aviso explícito e não falha (histórico legado tem 1681 commits não-CC `[EV]` — checar tudo seria falso-verde invertido). O workflow não é check requerido: falha de validação é sinal visível no run, nunca bloqueia merge.
- FR-006: resultados sobem como artifact (`suggested-version.txt`, changelog draft, log de erros do cog) e são resumidos no `$GITHUB_STEP_SUMMARY` com versão atual, última tag, sugerida e contagem de linhas do changelog.
- FR-007: `cog.toml` mínimo na raiz: `tag_prefix = "v"` e `[changelog]` template `remote` com remote/owner/repository do projeto — espelha os flags do workflow e documenta a derivação para runs locais.
- FR-008: nada de Tier 4 tocado: sem push, sem tag, sem release, sem `ALLOW_*`, sem secret além do `GITHUB_TOKEN` padrão (leitura); `release.yml`, required checks, pisos (170) e topologia `dev→main` inalterados. Nenhum dos quatro secrets de webhook dos deploys aparece no arquivo novo.

## Critérios de aceite
- Simulação local do passo de preparação (script + cog 7.0.0 na árvore real): caso bootstrap sem tag produz `v<versão Cargo>`; caso com tag local temporária == Cargo produz sugestão do `cog bump --auto --dry-run` e changelog restrito ao intervalo; `cog check -l -i` executa sobre o intervalo real mergeado em `main` (resultado registrado como observado, PASS ou FAIL honesto).
- YAML parseia; validadores verdes (`check_deploy_workflows.py` +self-test, `check_ci_canaries.py --self-test`, `check_ci_path_policy.py`, `check_gate_integrity.py` 170).
- Nenhum outro workflow/check alterado pelo diff.

## Não-objetivos
Auto-tag/auto-release; credencial de bot (NC-2); PR automático de bump (item DEFER 6); emenda Tier 4 (NC-1); substituir `release.yml`/SBOM; versionar o frontend (`0.0.1` fora do assert de lockstep); rodar a preparação fora de `main`/dispatch.
