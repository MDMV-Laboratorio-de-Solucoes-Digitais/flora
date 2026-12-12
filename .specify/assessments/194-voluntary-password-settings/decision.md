# Decision — 194 troca voluntária de senha em settings

**Veredito: go** (frontend conforme shape.md; endpoint e revogação já em produção pelas specs 191/193).

- Fecha o trânsito voluntário do ciclo de vida da credencial local (provisiona → força → rotaciona por iniciativa), reusando o form provado da spec 192 sem duplicar lógica.
- Critério 80/20 (Anexo F): candidato `SETTINGS-212a` IMPLEMENTAÇÃO, 3 × 4 × 2 × 3 × 4 = **288/3125** (placar registrado nas decisões dos ciclos 210/211, onde foi derrotado por dependência — revogação backend e UI forçada precediam).
- Risco contido: extração mecânica com suíte de regressão; seção oculta por default para OIDC/sessões antigas; zero mudança de backend.
