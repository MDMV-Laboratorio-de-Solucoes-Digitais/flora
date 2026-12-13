# Validation — 218 release prep automático no merge em main

**Approved** (2026-12-13, ciclo autônomo sob assessment 218 `Verdict: go` + gatilho R1 do operador).

| FR | Verdict | Evidence |
|---|---|---|
| FR-001 dispatch só push-main/manual, least privilege | PASS | YAML inspecionado; contents:read, timeout 10m, concurrency sem cancel |
| FR-002 cog pinado checksummed | PASS local / `[NV]` runner | pinos copiados do padrão SHA-pinado do `release.yml`; primeiro dispatch é a prova no runner |
| FR-003 derivação 3 casos sem criar tag/commit | PASS | simulações bootstrap (`0.39.0`) e tagged (`v0.40.0` do dry-run) em evidence.md |
| FR-004 changelog do intervalo + stderr preservado | PASS | 133 linhas no intervalo real da promoção #886; stderr em arquivo do artefato |
| FR-005 cog check pós-tag / aviso no bootstrap | PASS | `No errored commits` no intervalo real (leve e anotada); bootstrap registra SKIPPED |
| FR-006 artifact + summary | PASS por inspeção | 3 arquivos nomeados; summary com versão/tag/sugerida/modo/check/linhas |
| FR-007 cog.toml mínimo | PASS | aceito pelo cog 7.0.0 local nas simulações |
| FR-008 Tier 4 e gates intocados | PASS | nenhum push/tag/secret no diff; validadores verdes; oráculo 170 |

`[NV]` Remote CI no head exato do PR e ACR (tríade); instalação do cog no runner via install-action; primeiro merge real em `main` disparando o prep (ensaio manual via dispatch disponível após o merge em `dev`).

*Errata pós-ACR r1 (2026-12-13): FR-002 aprovada pelo mecanismo errado — o install-action pinado não tem manifest do cocogitto `[EV]`; mecanismo substituído por URL pinada + sha256 (ver converge/evidence). FR-006: o artefato entrega 4+ arquivos, não 3. Revalidação na ACR r2.*
