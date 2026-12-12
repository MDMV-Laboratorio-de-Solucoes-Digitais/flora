# Evidence — 228 Seed load harness (spec 210)

- Base: `github/dev@f345e2164d`; branch `feat/228-seed-load-harness`; head de código `2d0783dbec`; data: 2026-12-12.
- Venue: sondas CLI determinísticas locais (bash/node/stub); **nenhuma carga real executada** — k6 ausente no host e alvo 2vCPU/4GB inexistente aqui (passo 9 do roadmap segue `[NV]` escalado com comando exato no runbook).

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 0 | Abertura: inventário + drenagem | #843 MERGED pelo SWE 17:40:49Z (227 em produção, probes 200); 0 PRs abertos; LOAD-228a 360/3125 eleito (SECDEF prep 96, races-226 128, auditoria/tupla 72; GOV vedado) | PASS |
| 1 | `bash -n run-seed-load.sh`; `node --check` (cópia `.mjs`) de `k6-flora-load.js` | rc=0 em ambos | PASS |
| 2 | Sem `ALLOW_LOAD` (alvo local + token) | `REFUSED: ALLOW_LOAD=1 is required` rc=2 | PASS |
| 3 | Alvo `https://flora-api.mdmv.qzz.io` com `ALLOW_LOAD=1` | `REFUSED: target looks like production…` rc=2 | PASS |
| 4 | `FLORA_LOAD_RATE=999`; `FLORA_LOAD_DURATION_SECS=abc` | rc=2 (cap [1,50]; inteiro em [1,300]) | PASS |
| 5 | Sem k6 no PATH (token presente) | rc=2 com mensagem de instalação off-box; stdout mostra só `token=sha256:92e2a3caaa3b…` (grep do token no stdout = 0) | PASS |
| 6 | Stub k6 em PATH, `ALLOW_LOAD=1`, alvo `http://127.0.0.1:3000/` (barra final), results em `/tmp/opencode/g228/results` | rc=0; stub logou `run --out json=<results>/k6-<ts>.json <script>` + envs `FLORA_LOAD_*` (base normalizada sem barra); arquivo de resultado criado; token ausente do stdout | PASS |
| 7 | Stub com `K6_STUB_EXIT=99` | runner rc=99 (propagado) | PASS |
| 8 | `check_ci_path_policy.py` + `check_gate_integrity.py` | path-policy PASS (10 checks — `scripts/load/` cai no domínio `unknown`, espelhos intactos); oráculo PASS (**166 total**) | PASS |
| 9 | Corrida real 2vCPU/4GB + gerador off-box | não executada (sem host/k6); comando exato em `scripts/load/README.md` | **[NV] escalado §7(a)** |
| 10 | CI remoto + ACR no PR | [NV] até o PR | PENDING |

Incidentes registrados: (a) a primeira corrida do stub não criou o arquivo de resultado porque o stub só parseava `--out=` (o runner usa `--out json=` em dois args, forma correta do k6) — stub corrigido para as duas formas e sonda refeita verde; o artefato da rodada morta foi descartado, não citado como evidência. (b) Nenhum arquivo `.mjs` foi versionado: o `--check` de sintaxe rodou sobre cópia temporária em `/tmp/opencode` (o script k6 é ESM por natureza do runtime k6).

## Rodada ACR 1 (PR #844) — correções antes do merge

- ACR independente (subagente em contexto limpo): **CHANGES REQUESTED** — 1 blocker determinístico (denylist de produção case-sensitive: host maiúsculo burlava a recusa e atingia produção sem `ALLOW_PROD_LOAD=1`).
- Fixes aplicados: match da denylist sobre cópia lowercased da URL; falhas de `sha256sum`/`cd`/`mkdir`/`date` convertidas em `die` (exit 2 uniforme antes do k6); nome do arquivo de resultados com sufixo de PID (sem colisão no mesmo segundo); thresholds A3 do 031 (`http_reqs` ≥ 90% da taxa-alvo — 2 req/iteração — e `dropped_iterations count==0`); comentários/README honestos sobre o que é verificável em código vs atestado (host/off-box) e sobre o override `FLORA_LOAD_RESULTS_DIR`.
- Re-verificação local no head corrigido: sintaxe OK; sondas novas verdes — `https://FLORA-API.MDMV.QZZ.IO` e `https://Flora.mdmv.qzz.io` ⇒ rc=2; duas corridas stub no mesmo segundo ⇒ dois arquivos distintos; token fora do stdout.
