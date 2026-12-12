# Intake — 210 seed load harness

Pedido (operador, pacote "Fechar o Seed"): validação de carga. Ciclos 226/227 entregaram DMs completas e fiação IdP→tenant; restam do pacote itens Tier 4 (tag/release, flip RLS, envs de produção) e esta validação, hoje só desenhada em prosa de research (`docs/research/2026-11-16-031-load-restore-feasibility.md`), sem nenhum script executável no repo `[EV]` (k6/hey/wrk/vegeta ausentes; `test-flora.sh` é smoke sequencial single-token).
