# Decision — 210 seed load harness

Veredito: go

- **Problema [EV]**: validação de carga do Seed só em prosa (031); nenhum artefato executável, caps ou travas no repo.
- **Classificação**: `IMPLEMENTAÇÃO` — instrumento novo executável com consumidor nomeado; sem mudança de produto/gates.
- **Score 80/20**: impacto 3 × confiança 3 × fechamento 2 × esforço⁻¹ 4 × risco⁻¹ 5 = **360/3125**. Confiança 3: k6 ausente no host (execução real `[NV]` por desenho; travas prováveis localmente com stub). Fechamento 2: entrega o instrumento; a medição em si é passo escalado ao SWE com host real.
- **Consumidor nomeado:** SWE/operador que executará a validação 2 vCPU/4 GB (item do pacote "Fechar o Seed") sem reinventar script/caps/travas em prosa.
- **DoD:** script + runner versionados; sondas de recusa verdes localmente (sem `ALLOW_LOAD`, alvo de produção, sem k6, acima dos caps) e corrida com k6-stub provando fiação (args/env/arquivo de resultado); runbook com regra `[NV]`; tríade de merge (CI verde no head exato, evidência, ACR).
- **Rollback**: remover `scripts/load/` (nenhum runtime depende dele); nenhum check required referencia o harness.
- **Fora de escopo**: executar a carga real (host 2vCPU/4GB + gerador off-box — `[NV]` escalada); virar check de CI; soak/breakpoint; mudar thresholds do 031.
