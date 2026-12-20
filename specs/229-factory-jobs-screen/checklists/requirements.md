# Requirements Checklist: 229-factory-jobs-screen

## Spec quality

- [x] Histórias priorizadas e independentemente testáveis.
- [x] Cada FR observável (MUST/MUST NOT).
- [x] Edge cases cobrem offline, stale, autorização, volume e mídia.
- [x] Condições da 202 viraram FR (authz server-side, sem token no cliente, derivação, checklist, mídia, a11y).
- [x] Fora de escopo explícito.
- [x] Sem segredo, token ou path de outra sessão.

## Plan quality

- [x] Constituição do Flora checada por princípio (I–VI).
- [x] Fluxo de dados e modelo de authz declarados.
- [x] Spike nomeado para o que é `[NV]` (permissão concreta).
- [x] Fases com gate por etapa.
- [x] Riscos com mitigação.
- [x] Sem dependência nova, migração ou serviço novo.

## Flora rigor (NON-NEGOTIABLE)

- [x] TS strict, sem `any`, sem `console.log`.
- [x] Estados de erro/fallback em toda a tela.
- [x] Semântica ARIA, teclado e axe previstos.
- [x] Testes antes da implementação (TDD) e PR com screenshots quando houver UI.
- [x] Commits atômicos por arquivo e `gh` para PR.
