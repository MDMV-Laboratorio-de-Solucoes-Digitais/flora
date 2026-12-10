# Validate — 201 HITL round-trip (D15) (R4)

**Veredito: aprovado** (verificação executada; comportamento preservado — nenhum código Flora alterado).

- [x] Bug D15 com comportamento current/expected/preserved declarado no assessment existente; fix proposto em 2026-11-21 executado por evidência: produtor (ciclo 120) + round-trip (este ciclo).
- [x] Roteiro (`test-roadmap.md`) passos 1–4 PASS localmente; harness com `--self-test` anti-falso-verde.
- [x] Contrato bilateral provado contra os validadores **atuais** da Autonoma (verify + ingest), incluindo canonicalização/HMAC cruzados.
- [x] Divergência RT-004b registrada nos dois lados (bug test.md + INBOX da Autonoma); sem edição cross-repo.
- [ ] CI remoto GREEN no head exato do PR + ACR independente — pendente até o PR; merge em `dev` só com tríade.
- [NV] Wiring do harness no CI (runner sem árvore irmã); merge/promoção subsequentes são do fluxo §7.
