# Test roadmap — 218 screenshots antes/depois obrigatórios em PRs de UI (spec 200)

- Escopo/IDs: spec 200 FR-001…005 (correção retroativa dos ciclos 210/212/213/217 + regra permanente no AGENTS.md).
- Pré-condições: worktree própria de `github/dev@66083c96d`; builds atual e pré-217 (`9f2b96e81`) para os pares; PG18 descartável p/ sessão mintada.
- Superfícies: browser real (Playwright headless) nos dois builds, quando aplicável.
- Rollback: revert do merge (só PNGs documentais + uma linha de convenção).

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | Capturas novas: login (antes), login expirado (depois 213), settings sem seção (antes 212), header pré-217 (antes 217) | asserts de presença/ausência das superfícies verdes; PNGs conferidos visualmente | sim |
| 2 | Cópia dos depois existentes (210/212/217) p/ `captures/` | 10 PNGs versionados nos 4 diretórios | sim |
| 3 | Regra no AGENTS.md (seção Frontend) | bullet explícito de screenshots antes/depois obrigatórios | sim |
| 4 | PR com imagens embutidas + comentários pós-merge nos #795/#804/#807/#817 | links relativos renderizáveis no corpo do PR | parcial (pós-merge manual) |
| 5 | Tríade do PR do ciclo: CI head exato + ACR | required SUCCESS; sem blocker | parcial (ACR) |
