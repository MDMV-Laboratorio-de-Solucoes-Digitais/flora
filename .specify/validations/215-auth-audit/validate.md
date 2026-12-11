# Validate — 215 eventos de auditoria de autenticação (spec 197) (R4)

**Veredito: aprovado** (comportamento observável provado por contrato; logs por inspeção).

- [x] FR-003/005 provados pelo leg auth 31/31: resposta da troca carrega `revoked_sessions == 1` no cenário real de duas sessões; contratos anti-oracle do login (mesmo 401 para desconhecida/errada/inativa) intactos e verdes.
- [x] FR-001/002/004 por inspeção do diff: motivos internos estáticos, campos só `user_id`/contadores/booleanos, nenhum e-mail/senha/hash; respostas de erro byte-idênticas.
- [x] Piso do leg `auth` inalterado (31) — assert novo em teste existente; oráculo PASS (161).
- [ ] CI remoto GREEN no head exato do PR + ACR independente — pendentes até o PR.
- [NV] Captura dos eventos em runtime real com subscriber configurado (prova por inspeção + campo contratual); agregação OTLP (follow-up de observabilidade); exibição da contagem na UI (follow-up frontend).
