# Checklist — 193 revogação de sessões na troca de senha

- [x] FR-001 Método inativa só as sessões alheias (contagem confere no contrato)
- [x] FR-002 Falha de revogação aborta antes de rotacionar (ordem no handler)
- [x] FR-003 CAS com hash velho não grava nada (assert direto no repositório)
- [x] FR-004 Sessão atual refresha 200 pós-troca; resposta inalterada
- [x] FR-005 Leg auth verde com contrato novo; sessão alheia 401 no refresh; piso lockstep nos 3 lugares
