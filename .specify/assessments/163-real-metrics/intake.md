# Intake - 163 real metrics

- **Problema**: `GET /metrics` retorna constante estática (`flora_api_up 1`, `health.rs:100-124`) — nenhum contador real. Gap registrado em `ROADMAP.md:424` e `OBJETIVO.md:467` ("`/metrics` estático … sem métricas reais/OTLP").
- **Consumidor**: operador do Seed em VPS única (diagnóstico por `curl` manual + `check_endpoints.py`, sem servidor Prometheus — research 035), não um scraper implantado.
- **Tensão registrada**: ADR-0001:32 fixa o mecanismo "static `/metrics`"; research 027/029 recomendam esperar um scraper; research 035 propõe upgrade mínimo honesto (contadores agregados) para host único. Este ciclo adota 035 com emenda datada à ADR-0001 no mesmo PR.
