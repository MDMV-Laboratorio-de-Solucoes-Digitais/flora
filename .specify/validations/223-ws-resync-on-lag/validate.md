# Validation — 223 WS resync on lag

**Approved** (2026-12-13, ciclo autônomo sob assessment 223 `Verdict: go`).

| FR | Verdict | Evidence |
|---|---|---|
| FR-001 variante ResyncRequired | PASS | unit de serialização verde |
| FR-002 envio no Lagged (break em erro) | PASS | leitura do loop; leg websocket 13/13 |
| FR-003 cliente roda catch-up via helper único | PASS | unit TS novo verde; suíte server 160 |
| FR-004 testes dos dois lados | PASS | Rust unit + TS unit executados |
| FR-005 compatibilidade/protocolo preservado | PASS | aditivo; payload ausente coberto no unit; oráculo 170 |

`[NV]` Remote CI no head exato do PR e ACR (tríade). O lag real sob carga segue `[NV]` — o mecanismo está provado por unit/leg, não por produção.
