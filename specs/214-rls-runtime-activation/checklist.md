# Checklist — 214 RLS runtime activation

## Config & startup
- [ ] `migration_url` opcional com default `None`; vazio rejeitado na validação (teste unitário)
- [ ] Default sem a env: migrações pelo pool da app + exigência de bypass (comportamento atual preservado)
- [ ] `migration_url` setado: migrações só no pool dedicado, fechado ao terminar
- [ ] Não-bypass sem `migration_url`: startup falha com mensagem acionável, sem servir tráfego
- [ ] Não-bypass com `migration_url`: probe exige exatamente as 7 `flora_lookup_*` owned por `flora_secdef`

## Segurança / não-regressão
- [ ] Nenhuma policy, grant, schema ou handler alterado
- [ ] Nenhuma dependência nova; `cargo deny check bans licenses sources` verde
- [ ] Pisos do gate inalterados (15 legs/167) — `check_gate_integrity.py` PASS

## Ensaio & docs
- [ ] Ensaio positivo em PG descartável: login via secdef + select-org + tasks sob `flora_app`
- [ ] Caso negativo documentado (fail closed sem migration URL)
- [ ] Cabeçalho do bootstrap e `AGENTS.md` descrevem o procedimento opt-in + rollback
- [ ] Evidência versionada em `.specify/validations/214-rls-runtime-activation/`
