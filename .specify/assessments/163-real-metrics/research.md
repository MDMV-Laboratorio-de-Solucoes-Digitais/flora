# Research - 163

- `docs/research/2026-11-16-029-strict-clippy-metrics-closure.md`: não adicionar crate `prometheus` sem consumidor (custo cargo-vet/SBOM); plano em estágios se um scraper aparecer.
- `docs/research/2026-11-16-035-vps-operability-global.md`: upgrade mínimo honesto = contadores de request, histograma de duração, gauges do pool, sem servidor Prometheus/Grafana para host único.
- Alternativa avaliada e rejeitada neste ciclo: crate `prometheus`/`metrics` (nova dependência + vetting) e labels por rota (cardinalidade com UUIDs de workspace/org; endpoint é público sem auth).
- Nenhuma fonte externa nova: decisão ancorada no código (`rate_limit.rs` como precedente de middleware via Extension) e nas pesquisas internas acima.
