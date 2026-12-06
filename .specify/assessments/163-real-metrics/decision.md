# Decision - 163

Veredito: go

- **Classificação**: `IMPLEMENTAÇÃO` — comportamento observável muda (`/metrics` passa a emitir contadores reais); consumidor nomeado fora do ciclo (operador Seed via curl/`check_endpoints.py`).
- **Score**: impacto 3 × confiança 5 × fechamento 3 × esforço⁻¹ 3 × risco⁻¹ 4 = **540/3125**. Alternativa ranqueada: CORREÇÃO do flake WCAG no e2e do `/dms` (audit sem `settleAnimations()` na transição disabled→enabled; falso-vermelho advisory demonstrado em CI 47620702153 vs 47620742207) = 3×5×2×3×5 = 450 — fica como próximo candidato nomeado, sem misturar escopos neste PR.
- **DoD**: `curl /metrics` após tráfego real mostra `flora_http_requests_total` por método×classe, histograma de duração, pool e uptime crescentes entre scrapes; prova por `cargo test -p flora-api metrics` + `health::tests` + gates + CI remota. Fecha o gap de observabilidade de `ROADMAP.md:424` (parcial: OTLP continua diferido).
