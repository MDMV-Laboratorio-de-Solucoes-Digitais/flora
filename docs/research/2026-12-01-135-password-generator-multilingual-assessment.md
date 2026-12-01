# Avaliação Multilíngue, Benchmarks e Matriz Técnica — Gerador de Senhas Fortes e Provisionamento Local no Flora

**Data:** 2026-12-01 · **Ciclos:** `135-password-generator` & `137-password-generator-qualification` · **Status:** Consolidado (`[EV]` fontes primárias verificadas)

---

## 1. Autoridades e Normas Internacionais (13 Jurisdições / 11 Idiomas)

| Jurisdição / Idioma | Autoridade & Norma | Requisitos Críticos Aplicáveis ao Flora | URL Primária |
|---|---|---|---|
| **EUA (EN)** | **NIST SP 800-63B-4** (§3.1.1, jul/ago 2025) | **≥15 chars** para fator único; **≥64 chars** sem truncamento; permite **paste** e gerenciadores; atribuição aleatória por CSPRNG ou blocklist de senhas vazadas. | https://csrc.nist.gov/pubs/sp/800/63/b/4/final |
| **Global (EN)** | **OWASP ASVS v5.0** (V6.2 / V6.4, mai 2025) | **V6.2.1:** ≥15 chars recomendado; **V6.4:** credenciais iniciais geradas por CSPRNG e com rotação em primeiro uso quando emitidas por terceiros. | https://github.com/OWASP/ASVS |
| **Global (EN)** | **W3C Web Cryptography API** | `Crypto.getRandomValues` respaldado por CSPRNG do SO (cota 65.536 bytes); exige *rejection sampling* para eliminar viés de módulo (`rand % R`). | https://www.w3.org/TR/WebCryptoAPI/ |
| **Global (EN)** | **W3C WCAG 2.2 AA** (SC 3.3.8, 4.1.3, 2.5.8) | SC 3.3.8 permite paste/password managers; SC 4.1.3 anuncia status via `role="status"`/`aria-live="polite"` **sem jamais anunciar a senha em claro**; SC 2.5.8 ≥24×24 CSS px. | https://www.w3.org/WAI/WCAG22/Understanding/accessible-authentication-minimum |
| **Alemanha (DE)** | **BSI TR-02102-1 & IT-Grundschutz ORP.4 (A8/A22/A23)** | CSPRNG aprovado; KDF forte (Argon2id); *Initialpasswörter* emitidas por admin exigem troca no primeiro uso; sem expiração periódica cega. | https://www.bsi.bund.de/DE/Themen/Unternehmen-und-Behoerden/Informationen-und-Empfehlungen/Empfehlungen-des-BSI/IT-Grundschutz/IT-Grundschutz-Kompendium/IT-Grundschutz-Kompendium-Einzelansicht_DE/orp/orp_4.html |
| **França (FR)** | **ANSSI-PG-078 v2.0** | Fórmula $E = L \cdot \log_2(R)$; **≥80 bits** para fator único padrão e **128 bits** para tokens/segredos críticos; CSPRNG obrigatório. | https://cyber.gouv.fr/publications/recommandations-relatives-lauthentification-multifacteur-et-aux-mots-de-passe |
| **Reino Unido (EN)** | **NCSC UK & GOV.UK Design System** | NCSC: gerenciadores + senhas aleatórias únicas; GOV.UK: Show/Hide acessível, `autocapitalize="off"`, sem `spellcheck`, sem truncamento `maxlength`. | https://design-system.service.gov.uk/patterns/passwords/ |
| **Espanha (ES)** | **CCN-CERT (CCN-STIC-140 / 821) & INCIBE** | Senhas administrativas longas (≥12–16+ chars), únicas por serviço, sem contas compartilhadas; provisionamento por admin com troca imediata ou link temporário. | https://www.ccn-cert.cni.es |
| **Japão (JA)** | **IPA & NISC** | Excluir homóglifos (`0/O`, `1/I/l`, `2/Z`, `5/S`, `8/B`) para evitar falhas de transcrição manual; usar geração criptográfica nativa. | https://www.ipa.go.jp/security/vuln/websecurity/ |
| **Brasil (PT-BR)** | **CERT.br — Cartilha de Segurança** | Senhas longas, aleatórias, únicas por serviço, uso de gerenciadores e cuidado com *shoulder surfing*. | https://cartilha.cert.br/senhas/ |
| **Países Baixos (NL)** | **NCSC-NL** | Comprimento e unicidade acima de expiração periódica; senhas temporárias via CSPRNG e armazenamento com Argon2/PBKDF2. | https://www.ncsc.nl/onderwerpen/webapplicaties/ict-beveiligingsrichtlijnen-voor-webapplicaties |
| **Itália (IT)** | **ACN / Garante Privacy & AgID** | Argon2id com salt único por senha, proibição de hashes rápidos e Privacy/Security by Design. | https://www.agid.gov.it |
| **Coreia do Sul (KO)** | **KISA — 패스워드 선택 및 이용 안내서** | ≥8 chars com ≥3 classes ou ≥10 chars com ≥2 classes; senhas iniciais geradas por RNG seguro (`안전하게 생성된 난수`). | https://www.kisa.or.kr/20602/form?postNum=14&page=1 |
| **China (ZH)** | **TC260 / OSCCA (GB/T 22239-2019, GB/T 39786-2021, GM/T 0005-2021)** | Substituição de senhas padrão antes do go-live, hashing com salt e RNG submetido a testes estatísticos de uniformidade. | https://www.tc260.org.cn/ |
| **Noruega / Suécia (NO/SV)** | **NSM (Prinsipp 2.6 / 2.3.7) & MSB / CERT-SE** | Troca imediata de credenciais iniciais de fábrica, contas admin separadas, ≥12–16 chars e MFA resistente a phishing como evolução. | https://nsm.no/ |

---

## 2. Matemática de Entropia e *Rejection Sampling*

Para alfabeto de tamanho $R = 62$ (sem homóglifos `0O1lI` e sem `$`/aspas/barras) e $L = 24$ caracteres aleatórios agrupados em `xxxxxx-xxxxxx-xxxxxx-xxxxxx` (27 caracteres com 3 hífens):
- $H = 24 \cdot \log_2(62) \approx 142{,}9\text{ bits}$ (acima de ANSSI 80/128 bits, BSI ORP.4 e NIST SP 800-63B-4 ≥15 chars).
- **Eliminação de viés de módulo (`%`):** usando bytes `Uint8Array` de `crypto.getRandomValues`, $\lfloor 256 / 62 \rfloor \times 62 = 248$. Bytes $\ge 248$ são descartados (`byte < 248`), garantindo distribuição estritamente uniforme ($1/62$ por símbolo).
- **Garantia determinística das 4 classes:** candidatos sorteados que não contenham simultaneamente maiúscula, minúscula, dígito e símbolo seguro são rejeitados por inteiro (sem posições fixas), preservando uniformidade condicional e compatibilidade 100% com `PasswordService::validate_password`.

---

## 3. Benchmarks de Concorrentes e Suítes Self-Hosted (13 Referências)

1. **WordPress (`wp-admin/user-new.php`):** Padrão ouro inline — botão *Gerar senha*, campo visível imediato + toggle *Mostrar/Ocultar* (`aria-pressed`).
2. **Nextcloud:** Wizard de primeiro bootstrap sem senha hardcoded; admin UI suporta link de reset quando SMTP existe ou senha explícita offline.
3. **GitLab Self-Managed:** Bloqueio de takeover no primeiro boot; criação de usuário admin permite fallback offline explícito.
4. **Keycloak / Zitadel / Rocket.Chat:** Separam claramente bootstrap do operador de provisionamento de terceiros (`temporary: true` / `changeRequired: true` para futuras evoluções).
5. **Supabase Studio / Mattermost:** Falta de botão gerador inline aumenta erros 422 e empurra administradores para senhas fracas manuais.
6. **Apple Safari / iCloud Keychain:** Agrupamento por hífens (`xxxxxx-xxxxxx-xxxxxx`) reduz erros visuais e facilita cópia.
7. **1Password / Bitwarden / KeePassXC / Proton Pass:** Excluem caracteres ambíguos (`0O1lI`) e honram `data-1p-ignore`, `data-bwignore="true"`, `data-lpignore="true"`, `data-protonpass-ignore="true"` em campos administrativos de terceiros.

---

## 4. Competências Mapeadas (`npx skills find` / `npx skills use` sem instalação)

- **Locais:** `spec-driven-development`, `source-driven-development`, `security-and-hardening`, `frontend-ui-engineering`, `doubt-driven-development`.
- **Descobertas e inspecionadas de forma transiente (`npx skills use`, zero arquivos adicionados):** `better-auth/skills@email-and-password-best-practices`, `eyadkelleh/awesome-skills-security@security-passwords`, `wshobson/agents@wcag-audit-patterns`, `sveltejs/ai-tools@svelte-code-writer`, `ejirocodes/agent-skills@svelte5-best-practices`.

---

## 5. Vetores Adversariais (Doubt-Driven) & Decisões Autônomas (`ADOPT / ADAPT / DEFER / AVOID / REJECT`)

| Decisão | Item / Alternativa | Justificativa Técnica e de Segurança |
|---|---|---|
| **ADOPT** | Gerador client-side WebCrypto (`crypto.getRandomValues` + *rejection sampling* duplo, ~142,9 bits) | Zero tráfego de segredo em claro antes do hash; funciona offline/air-gapped no Seed. |
| **ADOPT** | Formato agrupado `xxxxxx-xxxxxx-xxxxxx-xxxxxx` (62 chars sem `0O1lI` e sem `$`/`"`/`'`/`\`/`` ` ``) | Alta legibilidade, zero erro de shell/dotenv/JSON e 100% compatível com `PasswordService::validate_password`. |
| **ADOPT** | Gate anti-lockout no `/bootstrap` quando gerado (`Copiar senha` **ou** checkbox `Confirmo que salvei`) | Evita lockout irreversível do bootstrap one-shot sem gravar arquivos em disco e sem atrito em digitação manual. |
| **ADAPT** | Atributos `data-1p-ignore`, `data-bwignore`, `data-lpignore`, `data-protonpass-ignore`, `data-form-type="other"` **somente** em `mode="admin-provision"` + aviso de histórico do clipboard | Impede envenenamento do cofre do admin em `/settings`, preserva captura do cofre no `/bootstrap`, e evita `writeText("")` destrutivo em `Win+V`/Universal Clipboard. |
| **DEFER** | Flag `must_change_password` no primeiro login de usuários provisionados pelo admin (Fase 2) | Recomendado por OWASP ASVS V6.4 / BSI ORP.4.A8 para contas de terceiros; requer migration SQL dedicada (fora do escopo Seed atual). |
| **DEFER** | Links de convite single-use via e-mail SMTP + Passkeys/WebAuthn pós-login (ADR-0008) | Exige infra SMTP transacional / fluxo WebAuthn dedicado. |
| **DEFER / AVOID** | `@zxcvbn-ts` (~591 KB gzipped) no Seed e EFF Diceware como formato primário | Incha bundle offline e passphrases puras falham na política de 4 classes do backend. |
| **AVOID** | API externa HIBP k-anonymity como requisito obrigatório no Seed | Introduz dependência de egresso externo em instalações self-hosted isoladas. |
| **REJECT** | Endpoint `POST /api/v1/auth/password/generate` no servidor; uso de `Math.random()` / `%` enviesado | Trafega segredos antes do hash, expõe logs de proxy/APM e introduz viés criptográfico. |
| **REJECT** | Sobrescrever senha de usuário já existente em `POST /api/v1/roles/members` | Risco crítico de *account takeover*; deve falhar fechado com `409 Conflict`. |
