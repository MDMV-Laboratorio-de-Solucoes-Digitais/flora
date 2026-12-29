# Validate — 231-setup-wizard-first-run (R4)

- **Data:** 2026-12-28 · **Status:** APROVADO
- **Upstream R1:** `.specify/assessments/setup-wizard-first-run/decision.md` (`Verdict: go`, `Go scope: conditional`, 6 Conditions)
- **Spec/plan/tasks/analyze/converge:** `specs/231-setup-wizard-first-run/*`
- **Roteiro/evidência:** `.specify/validations/231-setup-wizard-first-run/{test-roadmap,evidence}.md`

| FR | Evidência | Resultado |
|---|---|---|
| FR-001 discovery 200 vazio / 410 depois / no-store / POST intacto | `cargo test -p flora-api routes::bootstrap::tests` (8 passed); contrato DB `db_bootstrap_discovery_gates_and_exposes_only_allowlisted_fields`; `/bootstrap/status` segue 200/available=false após bootstrap | PASS |
| FR-002 payload allowlist sem segredos | testes unitários com sentinelas (`discovery_payload_never_serializes_secret_values`) + contrato DB procurando `sentinel-*`, `client_secret`, `jwt_secret`, `hmac_secret`; 10 ids fixos | PASS |
| FR-003 detecção Origin/Host/forwarded/host_kind/sugestão | unitários: fallback Origin inválido/`null`/credencial; forwarded ignorado com hops=0 e aceito com hops=1; local/ip/domain; sugestão `Flora`/`Minha Equipe`/`Acme` | PASS |
| FR-004 checks (public_url/CORS/OIDC/lockout/S3/search/realtime/hitl/email) | unitários de mismatch/same-origin local/cors; OIDC exige issuer+client_id+client_secret; search/realtime usam capabilities de runtime; e-mail sempre `unavailable` | PASS |
| FR-005 rota `/setup` 3 etapas + 410→/login + erro de rede | `setup.svelte.spec.ts` (7 testes browser) e `setup-wizard.e2e.ts` (5 passed); dados do contrato real na captura 02 | PASS |
| FR-006 redirecionamentos de primeira execução | `login-error.svelte.spec.ts` (11 testes, inclui redirect `/setup` e fail-closed); e2e "already-configured" e "empty installation landing root" | PASS |
| FR-007 formulário, revisão, validação e criação | browser spec: pré-preenchimento/selo de proveniência, erro resumido+inline+aria, link do resumo foca o campo (ids reais), senha gerada exige cópia/confirmação, POST body, login/auth, `/tasks`, 409 com ação login, 422 traduzido | PASS |
| FR-008 UI de checks/snippets/status | e2e verifica check `email` com `data-status=unavailable`, origem detectada, snippet e axe; checkRows ordena os 10 checks | PASS |
| FR-009 e-mail/SMTP/CPaaS honesto | string pt-BR "não incluído nesta versão do Flora (sem SMTP/CPaaS)"; sem variável fictícia; `DEFER` registrado no decision | PASS |
| FR-010 i18n e WCAG 2.2 AA | todos os textos novos via `t[...]`/`format`; `bun run check` 0 erros; axe WCAG 2.2 AA sem achados nas etapas 1–3 e no estado de erro de validação; alvos de link ≥24px medidos no e2e | PASS |
| FR-011 testes/contratos/floor | 8 unit Rust; 2 DB contracts novos; floor `bootstrap` 15 em `rust.yml` e `FLOORS`; gate oracle "15 floors intactos, 174 total"; Vitest server 40/210, client 8/46; e2e 5 passed | PASS |
| FR-012 docs/mídia/PR | assessment completo (`go` conditional), spec/plan/tasks/checklist/analyze/converge, roteiro/evidência, release, kit MDMV 9 páginas 1400×900 e 4 screenshots reais antes/depois | PASS |

**R4 APROVADO** para release documental e PR em `dev`. Limites `[NV]`: CI remoto no head exato, ACR independente e merge/promoção (Tier 4 SWE) são observados após o PR; leitor de tela real e usabilidade com operador ficam `[NV]` registrados no assessment.
