# Bug test — preflight de token (evidence, 2026-12-14)

| Passo | Comando/ação | Saída observada | Result |
|---|---|---|---|
| 1 local negativo | wrapper com k6 stubado no PATH + token lixo contra staging | exit **2**, `token preflight failed (HTTP 401)`, stub **não invocado** | PASS |
| 2 local positivo | wrapper + stub + token fresco (login→select-org 200) | exit 0, `token preflight ok (HTTP 200)`, stub invocado | PASS |
| 3 dispatch negativo | secret `FLORA_LOAD_TOKEN` substituído por lixo → `load-staging.yml` da branch (run 49349486644) | **exit code 2** em ~40s, mensagem de preflight 401, sem summary do k6; secret restaurado em seguida (17:35:36Z) | PASS |
| 4 dispatch positivo | secret válido → mesmo workflow (run 49349638536) | `token preflight ok (HTTP 200)` no log; checks **302/302**, `dropped_iterations=0`; run conclui failure só por **p95=508ms** do servidor (resíduo já escalado) | PASS (preflight) |

Notas:

- O passo 3 substituiu o secret real por lixo apenas para o dispatch negativo e o restaurou por re-mint logo após (valores nunca impressos; restore conferido por nome/data na listagem de secrets).
- A falha residual de p95 no passo 4 é do servidor de staging (mesma oscilação registrada no bug anterior), não do preflight — thresholds intactos, nenhuma carga gerada nos runs reprovados no preflight.

## Correção pós-ACR r1 (append-only)

ACR CORRECT com 1 médio (CR/LF no token parcelava o header do curl e o preflight podia passar onde o k6 falharia), 1 low (README sem `curl`) e 2 advisories. Corrigido: rejeição de whitespace/CR/LF no token antes do uso, `--disable` no curl do preflight (ignora `~/.curlrc`), sanitize do código HTTP para dígitos (`000` caso contrário), README com a dependência de `curl`. Re-prova local com stub: token CRLF → exit 2 sem invocar o k6; lixo → 401 exit 2; fresco → preflight ok, stub invocado. Advisory de argv aceito e documentado no código (chamada same-uid efêmera, corpo nunca impresso).
