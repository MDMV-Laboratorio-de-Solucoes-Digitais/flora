# Concept: Gerador CSPRNG Client-Side com Hardening Anti-Lockout e Provisionamento Atômico

- **Slug**: `137-password-generator-qualification`
- **Created**: 2026-12-01
- **Recommended option**: Option B — Gerador WebCrypto client-side agrupado (`xxxxxx-xxxxxx-xxxxxx-xxxxxx`) + gate anti-lockout no Bootstrap + provisionamento atômico `409`-safe em `/settings`

## Options

### Option A — Não construir (depender apenas de gerenciadores externos / OIDC)
- **Sketch**: Manter apenas campos manuais de senha sem gerador integrado e sem criação de conta local em `/settings`.
- **Appetite**: small
- **Trade-offs**: Zero código novo, mas mantém atrito no Bootstrap e bloqueia onboarding local sem OIDC/SMTP.
- **Rabbit holes**: Suporte recorrente de operadores travados no primeiro acesso.

### Option B — Gerador WebCrypto Client-Side Agrupado + Hardening UX/WCAG + Provisionamento Atômico (Recommended)
- **Sketch**: Gerador zero-dependência usando `crypto.getRandomValues` + *rejection sampling* duplo no formato `xxxxxx-xxxxxx-xxxxxx-xxxxxx` (~142,9 bits, zero homóglifos `0O1lI`, símbolos `!@%+=` seguros para shell/dotenv), componente reutilizável `PasswordGeneratorField.svelte` com modos `self` (Bootstrap, com trava *copiar ou confirmar salvamento* quando gerada) e `admin-provision` (`autocomplete="off"` + atributos `data-*-ignore`), além de provisionamento atômico sob `TenantTx` com `409` anti-takeover em `POST /api/v1/roles/members`.
- **Appetite**: small
- **Trade-offs**: Cobre 100% do Seed offline/single-VPS sem bloat de bundle ou migrations; admin ainda vê a senha inicial em `/settings` até Fase 2 (`must_change_password` / convite SMTP).
- **Rabbit holes**: *Modulo bias*, anúncio da senha em `aria-live`, envenenamento do cofre do admin, ou lockout por envio sem cópia no bootstrap.

### Option C — Passphrase EFF Diceware + `@zxcvbn-ts`
- **Sketch**: Embutir wordlist EFF (7.776 palavras) e estimador `@zxcvbn-ts` (~591 KB gzipped) no frontend.
- **Appetite**: medium
- **Trade-offs**: Passphrases puras não satisfazem a política de 4 classes do backend sem mutação artificial e aumentam significativamente o payload para ambientes Seed.
- **Rabbit holes**: Divergência entre passphrase legível e regex/validação do `PasswordService`.

### Option D — Endpoint HTTP no Servidor + Convites Obrigatórios por SMTP
- **Sketch**: `POST /api/v1/auth/password/generate` no Rust e links de convite por e-mail em `POST /roles/members`.
- **Appetite**: large
- **Trade-offs**: Elimina conhecimento da senha pelo admin, mas acopla o Seed a SMTP obrigatório e trafega segredos antes do hash via rede/proxies.
- **Rabbit holes**: Falha completa de onboarding em VPS sem SMTP configurado.

## Recommendation

Adotar **Option B** (consolidando decisões `ADOPT`/`ADAPT`/`DEFER`/`AVOID`/`REJECT` em `docs/research/2026-12-01-135-password-generator-multilingual-assessment.md`), pois resolve o atrito real do Bootstrap e da criação de usuários no Seed com ~142,9 bits de entropia CSPRNG, zero dependências novas e mitigação direta de todos os vetores adversariais identificados.

## Out of Scope (for the recommended option)

- `must_change_password` forçado em primeiro login de terceiros (`DEFER` Fase 2).
- Convites single-use por SMTP (`DEFER` Fase 2) e WebAuthn/Passkeys (`ADR-0008`).
- Endpoint servidor de geração de senhas (`REJECT`) e API externa HIBP obrigatória (`AVOID`).

## Assumptions to Validate

- `canSubmitGeneratedBootstrapPassword` impede envio acidental sem cópia/confirmação apenas quando o gerador foi acionado no Bootstrap.
- Testes E2E e `axe-core` confirmam zero regressões WCAG 2.2 AA após hardening.
