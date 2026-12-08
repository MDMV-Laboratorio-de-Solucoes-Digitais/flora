# Intake - 176

- **Origem**: Fase B1 do assessment `ci-cd-repaginacao` (Veredito go/ADAPT), após a Fase A (#677).
- **Problema [EV]**: `e2e-browser` (~8–9 min, advisory) roda em todo PR, inclusive docs-only, e `supply-chain-vet` roda mesmo sem mudança de dependências; o job e2e ainda usa `bun install` sem lockfile congelado nem cache.
- **Consumidor**: mantenedores (tempo de PR) e a confiabilidade do sinal advisory.
- **Escopo**: job `changes` determinístico; condicionar apenas jobs **não required**; hardening do e2e.
- **Fora de escopo**: path gating dos required (Fase B2, exige agregador e revisão da semântica do gate), merge queue (Fase C, SE).
