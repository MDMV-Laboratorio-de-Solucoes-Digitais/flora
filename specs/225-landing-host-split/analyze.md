# Analyze 225 — spec → plan → tasks consistency (read-only gate)

## Coverage
| FR | Plan step | Task | Covered |
|---|---|---|---|
| FR-001 | 1 | T001 | yes |
| FR-002 | 2 | T002 | yes |
| FR-003 | 3 | T003 | yes |
| FR-004 | 4 | T004 | yes |
| FR-005 | 6 | T005 | yes |

## Order check
Helper (T001) → hook (T002) e CTAs (T003), ambos dependentes só do helper → testes/provas (T004) → runbook (T005) → PR (T006).

## Ambiguities resolved here
- Host interno = sufixo `.mdmv.qzz.io` (cobre prod `flora.` e staging `flora-staging-web.`; localhost/preview e apex `mdmv.qzz.io` fora). A regra por sufixo evita variável de ambiente nova no build do frontend — nenhuma env de runtime existe hoje no app web além do `config.js` da API.
- 302 (temporário), não 301: a transição de domínio é reversível até o DNS público existir de fato; rollback = revert sem resíduo de cache permanente.
- `loginHref` em qualquer host ≠ público devolve `/login` relativo, preservando o comportamento atual em staging/localhost; só o host público absoluto muda (o callback OIDC registrado é a origem qzz.io).
- R6: chaves `225-T001`…`225-T006` reservadas; precedente 224 não criou issues (`gh issue list --search 224-T` vazio em 2026-12-14 `[EV]`) — mapeamento no corpo do PR, sem issue-sintoma.

## Risks
- Loop de redirect: só pathname `/` em host interno redireciona p/ `/login` (pathname distinto) — sem ciclo possível; provado nos testes T004 e no preview com Host falsificado.
- SSR/hidratação divergente no CTA: `page.url.hostname` é o mesmo no servidor e no cliente (adapter-node); prova no preview (grep do href no HTML servido).
- E2E local usa localhost → landing intacta; nenhum spec e2e navega pela raiz num host qzz.io.

## Verdict
Consistent. Proceed to implementation (taskstoissues: precedente 224, sem issues).
