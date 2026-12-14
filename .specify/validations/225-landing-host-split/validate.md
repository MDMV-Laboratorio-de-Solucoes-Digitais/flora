# Validation — 225 landing host-split

**Approved** (2026-12-14, ciclo autônomo sob assessment `landing-flora-mdmv-com-br` `Verdict: go`).

| FR | Verdict | Evidence |
|---|---|---|
| FR-001 helper puro hostRouting | PASS | 8 testes unitários verdes (matriz host×pathname) |
| FR-002 hook 302 só na raiz interna | PASS | preview `node build`: qzz.io `/` → 302 `/login`; público/localhost → 200; `/callback` 200 |
| FR-003 CTAs cientes do host | PASS | HTML servido: público = 2× `https://flora.mdmv.qzz.io/login`; localhost = 2× `/login` |
| FR-004 testes + preview | PASS | suíte server 169/169; capturas antes/depois conferidas |
| FR-005 runbook segundo domínio | PASS | seção nova em `deploy-coolify-cloudflare.md` §4 (DNS+Coolify como ato do operador) |

`[NV]` CI remoto no head exato do PR e ACR (tríade); DNS/TLS de `flora.mdmv.com.br` e domínio no painel Coolify — atos do operador (NC-1), fora deste PR. E2E Playwright completo não rodado localmente (advisory no CI; localhost intacto por construção + provado no preview).

## Correção pós-ACR r1 (2026-12-14)

Os 2 achados médios (SPA sem guarda; trailing-dot) e os 2 lows (HEAD; hook sem teste) da ACR r1 foram corrigidos e provados — detalhe e comandos em `evidence.md` (seção "Correção pós-ACR r1"). Vereditos FR-001…FR-005 acima seguem válidos e reforçados; `[NV]` inalterado.
- Pós-ACR r2: low do histórico corrigido (`location.replace`) e re-provado; veredito inalterado.
