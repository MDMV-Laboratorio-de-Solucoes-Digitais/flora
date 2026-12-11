# Validate — 211 revogação de sessões na troca de senha (spec 193) (R4)

**Veredito: aprovado** (comportamento provado por contrato DB ponta a ponta).

- [x] FR-001…004 provados pelo leg auth 31/31: só a sessão rotacionadora sobrevive (refresh 200), a alheia toma 401 no refresh, contagem de sessões ativas = 1; CAS direto no repositório (velho recusado sem gravar hash/flag; certo grava e limpa).
- [x] FR-005: piso `auth` 30→31 lockstep (rust.yml + FLOORS + AGENTS 161); oráculo PASS derivado dinamicamente; workspace test exit 0.
- [x] Resposta HTTP do change-password inalterada; falha de revogação aborta antes da rotação (ordem no handler); nenhum gate enfraquecido.
- [ ] CI remoto GREEN no head exato do PR + ACR independente — pendentes até o PR.
- [NV] Janela de corrida residual entre revogar e CAS sob rotação concorrente simultânea (mitigada: perdedor recebe 401 com a própria sessão viva p/ tentar de novo; provado só deterministicamente no repositório, não sob concorrência real), WebSocket sob revogação (revalidação periódica existente), troca voluntária em settings (follow-up frontend registrado).
