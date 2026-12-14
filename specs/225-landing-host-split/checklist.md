# Checklist — 225 landing host-split

- [x] Helper puro testado (interno `.mdmv.qzz.io` × público/localhost; raiz-only)
- [x] Hook intercepta só `GET /` em host interno → 302 `/login`; resto intacto
- [x] CTAs "Entrar" absolutos no host público, relativos nos demais
- [x] Preview com Host falsificado: qzz.io 302, .com.br 200+landing, `/callback` intacto
- [x] Capturas antes/depois versionadas e embutidas no PR (raw URL do head branch)
- [x] Runbook com o segundo domínio + DNS como ato do operador
- [x] Frontend check/lint/unit/build verdes; nenhum piso/lockfile tocado
