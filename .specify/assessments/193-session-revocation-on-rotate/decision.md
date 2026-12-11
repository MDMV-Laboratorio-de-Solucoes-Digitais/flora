# Decision — 193 revogação de sessões na troca de senha

**Veredito: go** (backend conforme shape.md; revogação em outros eventos fora de escopo).

- Fecha a limitação v1 documentada da spec 191 e o advisory de corrida verify→replace da ACR do #795, com contrato no leg `auth`.
- Critério 80/20 (Anexo F): candidato `REVOK-211a` IMPLEMENTAÇÃO, 3 × 4 × 2 × 4 × 4 = **384/3125** (placar registrado na decisão do ciclo 210). Derrotado: troca voluntária em settings (288).
- Risco contido: dois métodos de trait aditivos/estritos, um único caller do CAS, resposta HTTP inalterada; falha de revogação aborta antes da rotação (fail-closed).
