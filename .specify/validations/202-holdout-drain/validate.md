# Validate — 202 holdout surplus audit + fixes (R4)

**Veredito: aprovado** (fixes focados com regressão executada; comportamento preservado onde já estava correto).

- [x] Auditoria de equivalência impl×dev por diff de arquivos (não por prosa): conteúdo preservado já estava na dev via #747; duplicata histórica intocada.
- [x] Suíte holdout executada nos dois modos (plain 6/6; ignorada PG18 9/9) — antes vermelha (5 falhas classificadas), depois verde.
- [x] Bug real corrigido com regressão contratual no leg `auth` (29/29 executado em PG18) e bump de piso nos três lugares lockstep (rust.yml, FLOORS, AGENTS).
- [x] Endurecimento do verifier (JWK alg) sem quebrar unitários existentes (14 passed) nem o leg auth (29 passed).
- [x] Nenhum gate/check enfraquecido: oráculo PASS com os pisos novos (157 total derivados dinamicamente).
- [ ] CI remoto GREEN no head exato do PR + ACR independente — pendente até o PR; merge em `dev` só com tríade.
- [NV] Suíte holdout completa permanece manual (ignorada por desenho); os 3 testes puros recém-designorados rodam no gate normal.
