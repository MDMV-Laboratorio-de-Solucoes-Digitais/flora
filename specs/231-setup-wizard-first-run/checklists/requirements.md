# Checklist — 231-setup-wizard-first-run

- [x] Veredito `go` condicional do assessment com 6 Conditions carregadas como FRs verificáveis
- [x] `GET /bootstrap/discovery` só enquanto vazio, 410 depois, no-store, allowlist sem segredos
- [x] `POST /bootstrap` e `/bootstrap/status` inalterados (contrato atômico preservado)
- [x] Detecção é sugestão editável; `X-Forwarded-*` só com `trusted_proxy_hops > 0`; sem decisão de auth
- [x] Primeira execução abre `/setup`; já configurado volta a `/login`
- [x] E-mail/SMTP/CPaaS apresentado como indisponível no Seed (sem variável inventada; MX/CPaaS DEFER)
- [x] WCAG 2.2 AA: erro resumido+inline, `role=status`, ícone+texto, foco, metas ≥24 px, sem `autofocus`
- [x] i18n pt-BR via `t[...]`/`format`; sem string crua de backend
- [x] Testes determinísticos Rust unit + DB contract (floor 15) + TS unit + browser spec + e2e/axe
- [x] Roteiro/evidência, R4 validate, R7 release, mídia MDMV + screenshots reais, PR e tríade
