# Bug test — load harness VU sizing (evidence, 2026-12-14)

Todos os runs via `load-staging.yml` (dispatch manual, runner GitHub off-box, alvo staging, secret `FLORA_LOAD_TOKEN` por env — valores nunca impressos). Rótulo: comportamento do harness `[EV]`; validação de carga 2vCPU/4GB segue `[NV]` (atestação de caps do SWE pendente).

| Run | Ref | Parâmetros (rate/dur/VU) | dropped | checks | p95 | Verdict |
|---|---|---|---|---|---|---|
| 49282216411 (pré-fix) | dev | 5/30/40 | **1 ✗ (única causa)** | 300/300 | 200ms ✓ | FAILURE — o bug |
| 49322147011 | fix (token expirado) | 5/30/40 | **0 ✓** | 30.8% | 3.15s ✗ | FAILURE (token+host) |
| 49322434556 (controle negativo) | fix | 20/10/3 (faminto) | **133 ✗** | 50% | — | FAILURE esperado — guarda A3 íntegra |
| 49322658840 | fix (token fresco) | 5/30/40 | **0 ✓** | 300/300 | 418ms ✗ | FAILURE (p95 do servidor) |
| 49322971844 | fix (token fresco) | 5/30/40 | **0 ✓** | 66.7% | 983ms ✗ | FAILURE (host degradado) |

Leitura:

- **Bug corrigido `[EV]`**: `dropped_iterations=0` em 3/3 runs positivos pós-fix; o modo de falha original desapareceu sem tocar thresholds.
- **Token `[EV]`**: o run 49322147011 falhou `workspaces 200` 0/151 (secret mintado ~3h antes, sessão expirada); token fresco mintado (login→select-org 200) e secret atualizado via stdin → run seguinte com checks 300/300.
- **Resíduo de servidor `[EV]` (fora do escopo, para o SWE)**: nos mesmos parâmetros conservadores, o staging oscilou p95 200ms (pré-fix) → 418ms → 983ms com falhas de `/health/ready` sob carga; a latência mínima medida subiu de ~128ms para ~182ms entre runs do mesmo dia. Causa não diagnosticada aqui `[INF]` (contenção no host compartilhado é hipótese) — o harness agora atribui a falha ao servidor, como projetado. Atestação de caps via `docker stats` continua pendente para qualquer rótulo `[EV]` de validação.
