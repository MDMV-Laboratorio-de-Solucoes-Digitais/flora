# Converge 217 — load generator via GitHub Actions (append-only)

- Spec/plan/tasks/analyze convergidos sem desvios: o workflow encapsula o harness spec 210 sem tocá-lo (todas as travas — opt-in, denylist de produção, caps numéricos, fingerprint de token — permanecem enforcement único do script).
- Comportamento preservado declarado: nenhum workflow existente, check requerido, piso ou segredo muda; o arquivo novo não contém nenhum dos quatro secrets de webhook (o validador de deploy varre isso e segue verde).
- Limite honesto: a prova de execução real (exit 0/99) é `[NV]` até o operador atestar os caps do staging e provisionar o secret `FLORA_LOAD_TOKEN`; evidência local cobre os caminhos de recusa (exit 2) e o YAML.
- Pendente nesta data: CI remoto no head exato e ACR independente (tríade do PR).
