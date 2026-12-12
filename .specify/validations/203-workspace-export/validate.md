# Validate — 203 workspace export (spec 190) (R4)

**Veredito: aprovado** (comportamento novo exercitado por contratos DB; sem mudança de schema).

- [x] FR-001/002: guards por sessão+membership executados (403 não-membro, 422 cross-org provados no contrato).
- [x] FR-003/005: payload completo com todas as seções; loops sem truncamento (leg verde com conteúdo semeado em todas as seções).
- [x] FR-004: uma `TenantTx`, ordenação dos repos, soft-deleted fora pela semântica existente.
- [x] FR-006/007: exclusões (bytes/DMs) e montagem em memória documentadas no handler, spec e PR.
- [x] Piso `workspace` 3→5 lockstep (`rust.yml` + `FLOORS` + AGENTS 159); oráculo PASS derivado dinamicamente.
- [ ] CI remoto GREEN no head exato do PR + ACR independente — pendente até o PR; merge em `dev` só com tríade.
- [NV] UI de export (follow-up P1 fora da v1); comportamento sob workspaces muito grandes (memória) sem streaming.
