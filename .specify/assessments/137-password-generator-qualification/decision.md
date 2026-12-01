# Decision: Gerador de senhas fortes válidas com acionamento direto na criação de usuários e bootstrap

- **Slug**: `137-password-generator-qualification`
- **Decided**: 2026-12-01
- **Verdict**: go
- **Artifacts reviewed**: intake.md | research.md | problem.md | concept.md

## Scorecard

| Criterion | Rating | Justification |
|---|---|---|
| Problem validity | strong | Atrito comprovado no Bootstrap e ausência de provisionamento local em `/settings` sem OIDC/SMTP. |
| Evidence strength | strong | Respaldado por 13 jurisdições (NIST SP 800-63B-4, OWASP ASVS v5.0, WebCrypto, WCAG 2.2 AA, BSI, ANSSI, NCSC, IPA, CERT.br, NCSC-NL, ACN, KISA, TC260, NSM/MSB) e 13 benchmarks de mercado. |
| Value vs. inaction | strong | Desbloqueia First Seed Bootstrap e gestão de membros locais com zero dependências externas e zero migrations. |
| Feasibility / appetite | strong | Appetite `small`; stack Svelte 5 + WebCrypto + `TenantTx` já disponível e testado no repositório. |
| Strategic fit | strong | Alinhado ao padrão Seed 80/20 offline-first, ADR-0005 (`TenantTx`) e ADR-0008 (sem conflitar com evolução OIDC/Passkeys). |
| Risk posture | strong | Mitiga viés modular, takeover (`409`), vazamento em `Debug`/`aria-live`, autofill de admin e lockout no bootstrap one-shot. |

## Verdict & Rationale

**go** legítimo por mérito técnico, de segurança, acessibilidade e valor operacional (além de atender à imposição do SWE): os 6 critérios atingem `strong`, as contra-evidências estão endereçadas via `ADOPT/ADAPT` e os itens pesados (SMTP/rotação forçada/Passkeys) ficam devidamente registrados como `DEFER` de Fase 2.

## If needs-clarification

N/A — todas as questões bloqueantes foram qualificadas em `research.md` e `concept.md`.

## If go — Handoff to `/speckit.specify`

- **Problem**: Atrito/422 e risco de lockout ao criar senhas fortes no Bootstrap e ausência de criação de usuário local com senha forte em `/settings`.
- **Chosen approach**: Option B — Gerador WebCrypto CSPRNG agrupado (`xxxxxx-xxxxxx-xxxxxx-xxxxxx`) + `PasswordGeneratorField.svelte` (`self` com trava copiar-ou-confirmar / `admin-provision` isolado de cofre) + provisionamento `TenantTx`/`409` + paridade i18n.
- **In scope / out of scope**: Escopo: utilitário CSPRNG, componente Svelte 5, Bootstrap, `MemberManager`, `i18n`, testes unitários/E2E; fora de escopo: `must_change_password` com migration SQL, SMTP invites, `@zxcvbn-ts`, HIBP externo.
- **Success metrics**: 100% aderência `isValidFloraPassword`/`PasswordService`, 0 achados WCAG 2.2 AA, `409` anti-takeover, gate anti-lockout testado.
