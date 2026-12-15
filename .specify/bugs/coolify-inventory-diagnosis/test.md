# Testes — inventário Coolify NC-3 (2026-12-15)

## Roteiro executado (local, head da branch)

| Passo | Comando | Resultado esperado |
|---|---|---|
| YAML válido | `python3 -c "import yaml; yaml.safe_load(open('.github/workflows/coolify-inventory.yml'))"` | parse sem erro |
| Sintaxe bash dos `run:` | extração dos blocos + `bash -n` | sem erro de sintaxe |
| Filtros jq | fixtures sintéticas (applications/deployments/envs) pelos mesmos filtros do workflow | colunas novas presentes; env imprime só `.key` |
| Guardas de CI/deploy | `python3 scripts/ci/check_deploy_workflows.py && --self-test` | PASS |
| Oráculo de gate | `python3 scripts/ci/check_gate_integrity.py` | PASS (sem `--remote`: proteção viva é `[NV]` local por desenho) |

Saídas coladas na abertura do PR (passo "evidence" deste arquivo, append-only).

## Resultados locais `[EV]` (2026-12-15, worktree `nc3-inventory`)

- YAML: parse OK (4 steps); `bash -n` OK nos 4 blocos `run:`.
- jq em fixtures sintéticas: applications imprime header `name/uuid/status/build_pack/image_tag/source/git_branch` com `dockerimage`+tag `staging` na linha GHCR; extração Flora casa só a app `Flora*` com uuid; envs imprime `FLORA_API_BASE_URL`/`PATH` **sem** o valor sentinela da fixture (assertiva anti-vazamento PASS); deployments embrulhado em `.data` imprime commit truncado a 12.
- `check_deploy_workflows.py` → `deploy-workflows: PASS` (4 workflows); `--self-test` → PASS.
- `check_gate_integrity.py` → `gate-integrity: PASS` … `all 15 db contract floors intact (170 total)`.

## Prova viva (pós-push, pré-merge)

- `gh workflow run coolify-inventory.yml --ref fix/coolify-inventory-diagnosis`
  (read-only; não é deploy) → seção de aplicações com `uuid`/`image_tag`
  dos 4 apps `(GHCR)`, deployments por app e nomes de envs. Compara UUIDs
  com os do runbook §3 (`9q3wuuwkur2kl27py0si785n`, `bkmc2irzasaopemcprvajiin`,
  `uvykanlrkyp5dzrkktaj5bup`, `vww7nxjbnrly3mjsdueyajjw`) e decide a hipótese
  do webhook 404.

## Rollback

Reverter o commit do workflow restaura o inventário anterior; nenhum estado
externo é tocado pelo workflow (somente GETs com token de leitura).
