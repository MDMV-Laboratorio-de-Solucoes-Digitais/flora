# Idea Research: Gerador de senhas fortes válidas na criação de usuários e bootstrap

- **Slug**: `137-password-generator-qualification`
- **Created**: 2026-12-01
- **Evidence confidence (overall)**: high

## Users & Demand

- Operadores realizando o First Seed Bootstrap em instalações self-hosted Seed enfrentam rejeição `422` ao escolher senhas manuais que não atendem aos requisitos do `PasswordService` (`>=15` chars + 4 classes) — [source: `flora-core/src/services/password_service.rs`, `apps/frontend/src/routes/(auth)/+page.svelte`] (confidence: high).
- Administradores de organização em `/settings` não possuíam caminho de UI nem suporte em `POST /api/v1/roles/members` para provisionar um novo usuário local com senha forte em ambientes sem OIDC/SMTP — [source: `flora-api/src/routes/rbac.rs`, `apps/frontend/src/lib/components/rbac/MemberManager.svelte`] (confidence: high).

## Prior Art

- **WordPress (`wp-admin/user-new.php`)**: botão *Gerar senha* inline com revelação imediata e controle *Mostrar/Ocultar* — [source: https://wordpress.org] (confidence: high).
- **Nextcloud / GitLab Self-Managed / Rocket.Chat**: wizard de bootstrap one-shot sem senha padrão fixa e fallback explícito quando SMTP está ausente — [source: https://docs.nextcloud.com, https://docs.gitlab.com] (confidence: high).
- **Apple Keychain / 1Password / Bitwarden / KeePassXC**: formato agrupado por hífens e exclusão de homóglifos (`0O1lI`) mais atributos `data-1p-ignore`/`data-bwignore` — [source: https://developer.1password.com/docs/web/compatible-websites/] (confidence: high).

## Market & Context

- **13 jurisdições pesquisadas** (US NIST SP 800-63B-4 §3.1.1, OWASP ASVS v5.0 V6.2/V6.4, W3C WebCrypto, W3C WCAG 2.2 AA, DE BSI ORP.4/TR-02102-1, FR ANSSI-PG-078, UK NCSC/GOV.UK, ES CCN-STIC/INCIBE, JA IPA/NISC, PT-BR CERT.br, NL NCSC-NL, IT ACN/AgID, KO KISA, ZH TC260, NO NSM, SV MSB): convergência em CSPRNG sem viés de módulo, comprimento `>=15–24` caracteres (~80–142,9 bits), suporte a paste/gerenciadores e `aria-live` sem expor a senha em claro — [source: `docs/research/2026-12-01-135-password-generator-multilingual-assessment.md`] (confidence: high).

## Data & Constraints

- `flora-core/src/services/password_service.rs` exige `15..=1024` chars com maiúscula, minúscula, dígito e caractere especial, com Argon2id no servidor — [source: `flora-core/src/services/password_service.rs`] (confidence: high).
- `Crypto.getRandomValues` tem limite de 65.536 bytes por chamada e exige *rejection sampling* para evitar viés (`256 % 62 != 0`, limite `248`) — [source: https://www.w3.org/TR/WebCryptoAPI/] (confidence: high).
- `@zxcvbn-ts/language-en` adicionaria ~591 KB gzipped ao bundle e HIBP k-anonymity violaria operação offline/air-gapped do Seed — [source: `docs/research/2026-12-01-135-password-generator-multilingual-assessment.md`] (confidence: high).

## Evidence Against the Idea

- **1. Admin conhece temporariamente a senha inicial em `/settings`**: OWASP ASVS v5.0 V6.4 e BSI ORP.4.A8 preferem links de convite single-use via SMTP ou `must_change_password` no primeiro login; porém, o Seed não assume SMTP obrigatório — [source: https://github.com/OWASP/ASVS] (confidence: high).
- **2. Conflito de autofill no formulário do administrador**: campos `type="password"` em `/settings` podem induzir o cofre do admin a sobrescrever sua própria senha se faltarem `autocomplete="off"` e `data-*-ignore` — [source: https://developer.1password.com] (confidence: high).
- **3. *Shoulder-surfing* e vazamento auditivo em leitores de tela**: auto-revelar sem cuidado expõe tela compartilhada, e colocar o valor em `aria-live` lê a senha em voz alta (violação WCAG SC 4.1.3 / privacidade) — [source: https://www.w3.org/WAI/WCAG22/Understanding/status-messages] (confidence: high).
- **4. Persistência no histórico do clipboard do SO (`Win+V`, Universal Clipboard)**: navegadores não apagam o histórico do SO, tornando `writeText("")` em timer falso senso de segurança — [source: `docs/research/2026-12-01-135-password-generator-multilingual-assessment.md`] (confidence: high).
- **5. Lockout no First Seed Bootstrap one-shot**: se o operador gerar a senha, não copiar/salvar e enviar o formulário, perde o acesso inicial sem recuperação por e-mail — [source: `flora-api/src/routes/bootstrap.rs`] (confidence: high).

## Gaps & Open Questions

- [NEEDS CLARIFICATION: A rotação obrigatória `must_change_password` e convites SMTP ficarão em fase 2 (DEFER) com migration dedicada?]

## Sources

- https://csrc.nist.gov/pubs/sp/800/63/b/4/final (host: csrc.nist.gov, policy: verified-research)
- https://github.com/OWASP/ASVS (host: github.com, policy: allowlisted)
- https://www.w3.org/TR/WebCryptoAPI/ (host: www.w3.org, policy: verified-research)
- https://www.w3.org/WAI/WCAG22/Understanding/accessible-authentication-minimum (host: www.w3.org, policy: verified-research)
- https://cyber.gouv.fr/publications/recommandations-relatives-lauthentification-multifacteur-et-aux-mots-de-passe (host: cyber.gouv.fr, policy: verified-research)
- https://design-system.service.gov.uk/patterns/passwords/ (host: design-system.service.gov.uk, policy: verified-research)
- https://cartilha.cert.br/senhas/ (host: cartilha.cert.br, policy: verified-research)
- `docs/research/2026-12-01-135-password-generator-multilingual-assessment.md` (host: local-repo, policy: internal)
