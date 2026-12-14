# Bug assessment — token expirado só é descoberto no meio do run de carga

## Current behavior (observed)

Run 49322147011 (2026-12-14, `load-staging.yml`): o secret `FLORA_LOAD_TOKEN` havia sido mintado ~3h antes e a sessão expirou; o harness descobriu só via checks — `workspaces 200` 0/151, exit 99 por thresholds de checks/duração, indistinguível de uma falha do servidor até ler o log agregado. O run inteiro (setup do k6 + 30s de carga) foi desperdiçado e o diagnóstico inicial apontou para o host.

O wrapper (`scripts/load/run-seed-load.sh`) valida presença do token (passo 5) mas nunca a validade — apesar de a pré-condição 3 do README exigir token org-scoped válido.

## Expected behavior

Com token ausente **ou inválido/expirado** (o endpoint que o próprio harness usa responde não-200), o wrapper recusa com exit 2 e mensagem inequívoca ("token preflight failed ... (re-mint: login → select-organization)") **antes** de invocar o k6 — nenhuma carga é gerada e a causa não se confunde com saúde do servidor.

## Preserved (declarado antes do fix)

- Thresholds A1/A2/A3, caps, denylist de produção, opt-in `ALLOW_LOAD` e ordem das recusas existentes: intactos.
- O preflight é **um único GET** autenticado a `/api/v1/workspaces` (o mesmo endpoint do cenário), fora da janela medida pelo k6; corpo da resposta nunca é impresso, só o código HTTP.
- Token continua só em env; saída segue mostrando apenas o fingerprint sha256 já existente.
- Falha de rede no preflight (código 000) também recusa com exit 2 — sem preflight não há run confiável.
