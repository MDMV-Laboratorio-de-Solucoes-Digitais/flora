# Pesquisa Multilíngue e Decisões Arquiteturais — Gerador de Senhas Fortes e Provisionamento Local no Flora (Ciclo 135)

- **Data:** 2026-12-01
- **Ciclo / Spec:** `135-password-generator`
- **Cobertura idiomática real:** EN, DE, FR, ES, JA, PT-BR (fontes primárias oficiais + benchmarks OSS verificados no código/documentação).

## 1. Síntese Executiva

O backend do Flora (`flora-core/src/services/password_service.rs` e `flora-core/src/utils/validation.rs`) exige senhas locais com **comprimento `15..=1024`**, presença simultânea de **maiúscula ASCII**, **minúscula ASCII**, **dígito ASCII** e **ao menos um símbolo** de `!@#$%^&*()_+-=[]{}|;:,.<>?`, além de hash **Argon2id**. Hoje:
1. A tela de *First Seed Bootstrap* (`apps/frontend/src/routes/(auth)/+page.svelte`) possui apenas `<Input type="password" minlength={15} />`, sem `<form>` semântico, sem `autocomplete="new-password"` e sem gerador.
2. A tela de gerenciamento de membros (`apps/frontend/src/lib/components/rbac/MemberManager.svelte` + `POST /api/v1/roles/members`) só vincula usuários já existentes (`UserNotFound` caso o e-mail não exista), sem opção de provisionar conta local com senha.

A adoção de um gerador CSPRNG determinístico e auditável no frontend (`crypto.getRandomValues` com *rejection sampling* sem viés de módulo), acoplado ao provisionamento atômico opcional em `POST /api/v1/roles/members`, elimina a fricção operacional do Bootstrap e do onboarding admin mantendo ~142,9 bits de entropia efetiva e compatibilidade estrita com WCAG 2.2 AA.

## 2. Fontes Primárias Multilíngues

| Idioma | Órgão / Padrão | Diretriz-Chave Aplicável | Referência |
|---|---|---|---|
| EN | **NIST SP 800-63B-4** | Priorizar comprimento (≥15 chars), não impor rotação periódica nem truncamento arbitrário; suportar colar e gerenciadores (`autocomplete="new-password"`). | https://pages.nist.gov/800-63-4/sp800-63b.html |
| EN | **OWASP Authentication & Password Storage CS** | Argon2id no servidor; CSPRNG do navegador (`crypto.getRandomValues`) sem `Math.random()`; nunca logar segredos em texto claro. | https://cheatsheetseries.owasp.org/cheatsheets/Authentication_Cheat_Sheet.html |
| EN | **W3C Web Cryptography API** | `crypto.getRandomValues(Uint8Array)` é a fonte CSPRNG padrão em navegadores modernos; evitar viés de módulo usando *rejection sampling*. | https://www.w3.org/TR/WebCryptoAPI/ |
| EN | **W3C WCAG 2.2 AA** | SC 3.3.8 (Accessible Authentication — suportar copy/paste e password managers), SC 4.1.3 (Status Messages via `role="status"` `aria-live="polite"` sem anunciar a senha em claro), SC 1.4.3 / 1.4.11 (contraste ≥4.5:1 / ≥3:1). | https://www.w3.org/TR/WCAG22/ |
| DE | **BSI TR-02102-1 & IT-Grundschutz ORP.4** | Entropia mínima ≥ 100–120 bits para contas administrativas/raiz; separação clara entre segredo gerado e canal de entrega. | https://www.bsi.bund.de/DE/Themen/Unternehmen-und-Organisationen/Standards-und-Zertifizierung/Technische-Richtlinien/TR-nach-Thema-sortiert/tr02102/tr02102_node.html |
| FR | **ANSSI-PG-078 v2.0** | Recomenda ≥ 128 bits para contas privilegiadas e geração por fonte criptográfica uniforme sem redução modular enviesada. | https://cyber.gouv.fr/publications/recommandations-relatives-lauthentification-multifacteur-et-aux-mots-de-passe |
| ES | **CCN-CERT / INCIBE** | Senhas administrativas longas, aleatórias, únicas por sistema e com proteção contra enumeração/sobrescrita em fluxos de criação. | https://www.incibe.es/empresas/blog/politica-de-contrasenas |
| JA | **IPA / NISC** | Evitar caracteres ambíguos/homóglifos (`0/O`, `1/l/I`) quando há transcrição manual eventual e garantir clareza operacional. | https://www.ipa.go.jp/security/ |
| PT-BR | **CERT.br (Cartilha de Segurança — Senhas)** | Uso de gerenciadores, senhas longas com combinação de classes e nunca reutilizar credenciais entre serviços. | https://cartilha.cert.br/senhas/ |
| EN | **GOV.UK Design System — Password Pattern** | Permitir botão *Show/Hide* acessível, preservar `<form>` semântico e evitar anúncios verbosos de leitores de tela expondo o valor da senha. | https://design-system.service.gov.uk/patterns/passwords/ |

## 3. Benchmarks de Mercado & OSS (8 referências)

- **1Password / Bitwarden (`xxxxxx-xxxxxx-xxxxxx-xxxxxx`):** Agrupamento com hífens facilita conferência visual e cópia; formato agrupado de 24 caracteres aleatórios + 3 hífens (27 chars) em alfabeto de 62 símbolos entrega `log2(62^24) ≈ 142,9 bits` — acima de BSI ORP.4 e ANSSI v2.0.
- **Apple Strong Passwords & WordPress `wp_generate_password`:** Auto-preenchimento/exibição imediata na criação para permitir verificação antes de salvar (`type="text"` após clique explícito no gerador, com botão Mostrar/Ocultar).
- **Supabase Auth / GitLab / Nextcloud / Zitadel:** Separam *bootstrap* (`autocomplete="new-password"`) de *admin-provision* (`autocomplete="off"`, `data-1p-ignore`, `data-bwignore`, `data-lpignore`) para impedir que o navegador/gerenciador sobrescreva a senha do próprio administrador com a senha temporária de um terceiro.

## 4. Decisões Autônomas (`ADOPT / ADAPT / DEFER / AVOID / REJECT`)

| Decisão | Item | Justificativa |
|---|---|---|
| **ADOPT** | CSPRNG `crypto.getRandomValues` + *rejection sampling* duplo (byte `< 248` para alfabeto 62 + rejeição de candidato sem as 4 classes) | Elimina viés de módulo (`%`) e garante entropia uniforme (~142,9 bits) e 100% de aderência a `PasswordService::validate_password`. |
| **ADOPT** | Alfabeto de 62 chars sem homóglifos (`0O1lI`) e sem `$`/aspas/barras (`!@%+=`) no formato `xxxxxx-xxxxxx-xxxxxx-xxxxxx` | Zero erros de transcrição, seguro para shells/YAML/URIs, e contém as 4 classes exigidas pelo backend. |
| **ADOPT** | Componente reutilizável `PasswordGeneratorField.svelte` com `mode="self" \| "admin-provision"` | Reuso limpo entre Bootstrap (`(auth)/+page.svelte`) e `MemberManager.svelte`, respeitando semântica de gerenciadores de senha. |
| **ADOPT** | Provisionamento atômico opcional (`display_name` + `password`) em `POST /api/v1/roles/members` sob `TenantTx` com `409 Conflict` anti-takeover | Permite que o admin crie conta local + membership numa única transação e bloqueia sobrescrita de senha de usuário já existente. |
| **ADAPT** | Auto-revelação (`type="text"`) apenas após clique explícito em *Gerar senha forte* + `role="status"` sem interpolar o valor | Atende usabilidade (Apple/GOV.UK) e WCAG 2.2 SC 4.1.3 sem vazar a senha para leitores de tela em voz alta. |
| **DEFER** | Fluxo de *reset/force-change password* no primeiro login e convite por e-mail SMTP | Fora do escopo 80/20 Seed atual (sem servidor SMTP obrigatório no Seed). |
| **AVOID** | Uso de `Math.random()`, `%` direto sem *rejection sampling*, ou geração via endpoint HTTP | `Math.random()` não é criptográfico; geração no servidor trafegaria segredos desnecessariamente antes do cadastro. |
| **REJECT** | Permitir que `POST /api/v1/roles/members` redefina senha de usuário já cadastrado quando `password` é enviado | Risco crítico de *account takeover* por admin de outra org ou erro operacional; deve falhar fechado com `409 Conflict`. |
