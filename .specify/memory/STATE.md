# STATE — sessão 2026-12-16 — spec 228 settings criar org/workspace (ciclo 80/20 v5.1)

**Atualizado:** 2026-12-16 · **session_title:** `Flora - spec 228 settings criar org/workspace` · **session_id:** `orch-20261216T1300-228-settings-create` · **Alvo:** worktree `settings-create-fix`, branch `feature/228-settings-create-org-workspace` (base `github/dev@6e50a631e`)

## Bloco 5 — decisão 80/20 (antes da implementação)

- **Candidato:** `SETTINGS-CREATE` (CORREÇÃO) — organização envia `{name, slug}` (slug derivado/editável) e os dois formulários exibem sucesso/erro traduzido; specs de browser novos.
- **Consumidor:** usuária real em staging (`qa-staging`) sem retorno ao criar organização/workspace; assess `settings-create-org-workspace` com `Verdict: go` (R1 satisfeito).
- **Placar:** impacto 4 × confiança 5 × fechamento 3 × esforço⁻¹ 4 × risco⁻¹ 5 = **1200**.
- **DoD:** FR-001..006 cobertos por 6 testes de browser; `bun run check`/`lint` limpos; server 176; oráculo 172; R4 `validate.md` aprovado e R7 `release.md` produzidos; R6 com issues 228-T001..T007 mapeadas; tríade no PR antes do merge em `dev`.
- **Abertura `[EV]`:** `dev@6e50a631e` = `github/dev`; único PR aberto é a promoção #979 (fila do SWE, intocada); checkout principal com paths alheios preservados.
- **Fora de escopo:** unificar com `select-org`, RBAC, contrato de API, redesign.

---

# STATE — sessão 2026-12-16 — runbook NC-3 com UUIDs atuais e mídia (ciclo 80/20 v5.1)

**Atualizado:** 2026-12-16 · **session_title:** `Flora - runbook NC-3 com UUIDs atuais e mídia` · **session_id:** `orch-20261216T1640-runbook-nc3` · **Alvo:** worktree `runbook-nc3`, branch `docs/runbook-nc3-refresh` (base `github/dev@4a2397f89`)

## Bloco 5 — decisão 80/20 (antes da implementação)

- **Candidato:** `RUNBOOK-NC3` (GOVERNANÇA) — atualiza `docs/governance/deploy-coolify-cloudflare.md`: UUIDs atuais dos 4 apps, nota de NC-3 concluída (pull-only, limites, pacotes públicos), probe 16 funções, deploy por painel enquanto webhooks não rotacionam; mídia didática `docs/media/runbook-nc3/` (identidade MDMV + logo, padrão #979).
- **Falsidade demonstrada (elegibilidade GOVERNANÇA):** o runbook listava UUIDs antigos que causaram a caça ao webhook 404; afirmava apps Git-source e probe de 14 funções.
- **Consumidor:** operador/agente que consulta o runbook antes de deploy ou diagnóstico de webhook.
- **Placar:** impacto 3 × confiança 5 × fechamento 3 × esforço⁻¹ 5 × risco⁻¹ 5 = **1125**.
- **DoD:** tabela/notas com fatos `[EV]` (inventário 49541066482/49520155503, PRs #968/#976/#987); mídia HTML+PNG headless determinística com logo oficial; nenhum floor/gate tocado; tríade (CI head exato + mídia + ACR) antes do merge em `dev`.
- **Abertura `[EV]`:** `dev@4a2397f89` = `github/dev` (reconciliado pós-#979); `main@9a3e722ef`; 0 PRs abertos; checkout com paths alheios preservados (`AGENTS.md`, `Cargo.lock`, `OBJETIVO.md`, `ROADMAP.md`) e o assess não versionado.
- **Tokens (pedido do operador):** inventário de escopo executado por metadados (67 arquivos, nenhum valor impresso): github 200×3 + 401×2; gitlab 200×1; cloudflare 401×5 + 400×3 (não-tokens); coolify 403×2; forgejo 403×3; 48 sem sonda (chaves de LLM, stripe-test, HMAC, ids, conn-strings).
- **Fora de escopo:** rotacionar webhooks (Autonoma), mudar gates, deploy.

---

# STATE — sessão 2026-12-16 — Enter envia o login (form) (ciclo 80/20 v5.1)

**Atualizado:** 2026-12-16 · **session_title:** `Flora - Enter envia login (form)` · **session_id:** `orch-20261216T0400-login-enter` · **Alvo:** worktree `login-enter`, branch `fix/login-enter-submit` (base `github/dev@69d27bbfa`)

## Bloco 5 — decisão 80/20 (antes da implementação)

- **Candidato:** `LOGIN-ENTER` (CORREÇÃO) — envolver o ramo de login em `<form novalidate class="contents" onsubmit=…handleLogin>`, "Entrar" `type="submit"`, SSO `type="button"`, + teste de regressão no spec de browser existente.
- **Consumidor:** qualquer usuário do login local (staging/produção) que digita a senha e aperta Enter — hoje o Enter é inerte só nesta tela `[EV por leitura]`.
- **Placar:** impacto 3 × confiança 5 × fechamento 2 × esforço⁻¹ 5 × risco⁻¹ 5 = **750**.
- **DoD:** spec de componente com Enter→submit verde em Chromium headless; `bun run check`/`lint` limpos; suíte server 176/176; tríade (CI head exato + roteiro `.specify/bugs/login-enter-submit/test.md` + ACR independente) antes do merge em `dev`.
- **Abertura `[EV]`:** `dev@69d27bbfa` = `github/dev`; bootstrap branch e `PasswordChangeForm` já usam form+submit (defeito isolado no ramo de login); nenhuma mudança de API.
- **Fora de escopo:** validação client-side nova, i18n, mudanças visuais (form com `contents` preserva o layout).

---

# STATE — sessão 2026-12-15 — lookup secdef no add-member pré-membership (ciclo 80/20 v5.1)

**Atualizado:** 2026-12-15 · **session_title:** `Flora - lookup secdef no add-member pré-membership` · **session_id:** `orch-20261216T0330-oidc-addmember-fix` · **Alvo:** worktree `oidc-addmember-fix`, branch `fix/oidc-addmember-visibility` (base `github/dev@09e921b7f`)

## Bloco 5 — decisão 80/20 (antes da implementação)

- **Candidato:** `OIDC-ADDMEMBER` (CORREÇÃO) — `find_by_email_in_tx` via `flora_lookup_user_by_email` e `create_in_tx` via `flora_insert_user`, com contrato novo (floor 12→13, total 172).
- **Consumidor:** operador vinculando o usuário OIDC recém-provisionado à org de staging — primeiro login SSO concluiu (`New user registered via OIDC` `[EV]`), mas o add-member falharia `UserNotFound` sob FORCE RLS para esse usuário pré-membership.
- **Placar:** impacto 5 × confiança 5 × fechamento 4 × esforço⁻¹ 4 × risco⁻¹ 4 = **1600**.
- **DoD:** contrato `db_secdef_oidc_addmember_lookup_without_membership` (negativo direto + lookup/insert definer sob role app com GUC) verde no leg DB; oráculo 172 PASS; fmt/clippy/check limpos; tríade (CI head exato + roteiro `.specify/bugs/oidc-addmember-visibility/test.md` + ACR independente) antes do merge em `dev`.
- **Abertura `[EV]`:** `dev@09e921b7f` = `github/dev`; funções definer já existem no DB (migration #976 aplicada em staging); únicos callers de `find_by_email_in_tx` são os dois fluxos de add-member em `rbac.rs`.
- **Fora de escopo:** vincular membership (ato UI do operador), produção, gates 2–4.

---

# STATE — sessão 2026-12-15 — escritas secdef de usuário OIDC (ciclo 80/20 v5.1)

**Atualizado:** 2026-12-15 · **session_title:** `Flora - escritas secdef de usuário OIDC (bind/insert)` · **session_id:** `orch-20261216T0245-oidc-secdef-writes` · **Alvo:** worktree `oidc-secdef-writes`, branch `fix/oidc-user-writes-secdef` (base `github/dev@4e7f59d19`)

## Bloco 5 — decisão 80/20 (antes da implementação)

- **Candidato:** `OIDC-SECDEF-WRITES` (CORREÇÃO) — migration com `flora_bind_oidc_subject` + `flora_insert_user` (SECURITY DEFINER, padrão 20261213), repo roteando `create`/`set_oidc_subject_if_absent`, probe de startup 14→16, espelho no bootstrap script e contrato novo (floor 11→12, total 171).
- **Consumidor:** login SSO de staging — callback 500 silencioso `[EV]` (log 02:11Z): sob `flora_app`, o INSERT/JIT viola o WITH CHECK membership-based do RLS forçado em `users` (schema conferido no DB de staging pelo operador).
- **Placar:** impacto 5 × confiança 5 × fechamento 5 × esforço⁻¹ 3 × risco⁻¹ 4 = **1500**.
- **DoD:** contrato `db_secdef_oidc_user_writes_without_guc` cobre insert+lookup+bind CAS sob role app sem GUC; oráculo PASS com floor novo; fmt/clippy/testes verdes; tríade (CI head exato + roteiro `.specify/bugs/oidc-secdef-user-writes/test.md` + ACR independente) antes do merge em `dev`.
- **Abertura `[EV]`:** `dev@4e7f59d19` = `github/dev`; único caller de `create()` é o JIT OIDC (`create_in_tx` cobre os fluxos tenant); probe atual exige 14 (nenhum teste trava o número fora `main.rs`).
- **Fora de escopo:** membership/select-org (camada seguinte), produção, gates 2–4.

---

# STATE — sessão 2026-12-15 — fallback userinfo para claims do ID token (ciclo 80/20 v5.1)

**Atualizado:** 2026-12-15 · **session_title:** `Flora - fallback userinfo para claims do ID token` · **session_id:** `orch-20261215T2135-oidc-userinfo-fix` · **Alvo:** worktree `oidc-userinfo-fix`, branch `fix/oidc-userinfo-fallback` (base `github/dev@e57489470`)

## Bloco 5 — decisão 80/20 (antes da implementação)

- **Candidato:** `OIDC-USERINFO` (CORREÇÃO) — preencher `email`/`email_verified`/extras ausentes do ID token via `userinfo_endpoint`, amarrado ao `sub` verificado, sem sobrescrever presentes.
- **Consumidor:** login SSO de staging — log nomeou `email_verified=None` `[EV]` 20:00Z (Zitadel omite claims profile/email do ID token por padrão OIDC Core); toggle do console não surtiu efeito observável.
- **Placar:** impacto 5 × confiança 5 × fechamento 5 × esforço⁻¹ 4 × risco⁻¹ 4 = **2000**.
- **DoD:** 4 testes novos do merge (preenche/mismatch/não-sobrescreve/não-pareia-fontes) + 16 existentes verdes; fmt/clippy/`flora-tests check` limpos; tríade (CI head exato + roteiro `.specify/bugs/oidc-userinfo-fallback/test.md` + ACR independente) antes do merge em `dev`.
- **Abertura `[EV]`:** `dev@e57489470` = `github/dev`; discovery do provedor lista `userinfo_endpoint` e claims email suportados; credenciais provadas por sonda (400≠401).
- **Fora de escopo:** mudar gates de aceitação, produção, gates 2–4, toggle do console (vira redundante quando o fallback estiver no ar).

---

# STATE — sessão 2026-12-15 — logs em todos os ramos silenciosos OIDC (ciclo 80/20 v5.1)

**Atualizado:** 2026-12-15 · **session_title:** `Flora - logs nos demais ramos silenciosos OIDC` · **session_id:** `orch-20261215T2130-oidc-silent-branches` · **Alvo:** worktree `oidc-silent-fix`, branch `fix/oidc-silent-branches-log` (base `github/dev@da8abaed0`)

## Bloco 5 — decisão 80/20 (antes da implementação)

- **Candidato:** `OIDC-SILENT` (CORREÇÃO/observabilidade) — `warn!` seguro em todos os retornos `OidcProvider` ainda silenciosos de `oidc.rs`.
- **Consumidor:** operador+(agente) na próxima tentativa SSO — o 503 persistente não nomeava ramo (advisory medium da ACR do #973 mapeou os candidatos: kid/alg/discovery/id_token).
- **Placar:** impacto 4 × confiança 5 × fechamento 3 × esforço⁻¹ 5 × risco⁻¹ 5 = **1500**.
- **DoD:** varredura programática com 0 silenciosos; 16 testes OIDC verdes; fmt/clippy limpos; tríade (CI head exato + roteiro `.specify/bugs/oidc-silent-branches-logging/test.md` + ACR independente) antes do merge em `dev`. Nenhuma regra muda.
- **Abertura `[EV]`:** `dev@da8abaed0` = `github/dev`; camadas provadas: cookie `None`, troca de código OK (callbacks 971ms), credenciais aceitas (sonda 400≠401), e-mail verificado no console.
- **Fora de escopo:** corrigir a causa-raiz (depende do ramo nomeado), produção, gates 2–4.

---

# STATE — sessão 2026-12-15 — logs nos ramos silenciosos de claims OIDC (ciclo 80/20 v5.1)

**Atualizado:** 2026-12-15 · **session_title:** `Flora - logs nos ramos silenciosos de claims OIDC` · **session_id:** `orch-20261215T2030-oidc-claims-log` · **Alvo:** worktree `oidc-claims-log`, branch `fix/oidc-claims-logging` (base `github/dev@55da0162e`)

## Bloco 5 — decisão 80/20 (antes da implementação)

- **Candidato:** `OIDC-CLAIMS-LOG` (CORREÇÃO/observabilidade) — `tracing::warn!` seguro (presença/booleano, sem valores) nos 4 ramos silenciosos de rejeição de claims.
- **Consumidor:** operador+(agente) no próximo login SSO de staging — hoje o callback 503 não nomeia o ramo (`email_verified`/email/nonce/sub) no log `[EV]` 20:00Z.
- **Placar:** impacto 4 × confiança 5 × fechamento 3 × esforço⁻¹ 5 × risco⁻¹ 5 = **1500**.
- **DoD:** 16 testes OIDC existentes verdes; fmt/clippy limpos; tríade (CI head exato + roteiro `.specify/bugs/oidc-claims-logging/test.md` + ACR independente) antes do merge em `dev`. Nenhuma regra de aceitação muda.
- **Abertura `[EV]`:** `dev@55da0162e` = `github/dev`; camadas provadas ao vivo: cookie `None` emitido, discovery 200, sonda de credenciais 400≠401, troca de código OK (callback 503 silencioso), e-mail verificado no console.
- **Fora de escopo:** alterar gates de claims, console Zitadel (checagem paralela do operador), produção.

---

# STATE — sessão 2026-12-15 — fix aud em lista do ID token OIDC (ciclo 80/20 v5.1)

**Atualizado:** 2026-12-15 · **session_title:** `Flora - fix aud em array do ID token (Zitadel)` · **session_id:** `orch-20261215T1710-oidc-aud-fix` · **Alvo:** worktree `oidc-aud-fix`, branch `fix/oidc-aud-array` (base `github/dev@dcc1b52ad`)

## Bloco 5 — decisão 80/20 (antes da implementação)

- **Candidato:** `OIDC-AUD` (CORREÇÃO) — `IdTokenClaims.aud: Vec<String>` com deserialização string-ou-lista.
- **Consumidor:** operador em login SSO staging — após cookie (#971) e troca de código provados, o log mostra `invalid type: sequence, expected a string` na verificação do ID token `[EV]` 2026-12-15T16:49Z.
- **Placar:** impacto 5 × confiança 5 × fechamento 5 × esforço⁻¹ 5 × risco⁻¹ 5 = **3125** (terceiro e último defeito de integração com o Zitadel real; destrava o callback).
- **DoD:** token com `aud` lista verifica em teste (novo) e o de string continua verde; fmt/clippy/check de `flora-tests` limpos; tríade (CI head exato + roteiro `.specify/bugs/oidc-aud-array/test.md` + ACR independente) antes do merge em `dev`.
- **Abertura `[EV]`:** `dev@dcc1b52ad` = `github/dev`; camadas anteriores provadas ao vivo (cookie `None` emitido, discovery 200, sonda de credenciais 400≠401); credenciais/valores nunca impressos.
- **Fora de escopo:** `email_verified` e demais claims (próxima camada se o log acusar), produção, gates 2–4.

---

# STATE — sessão 2026-12-15 — fix cookie state OIDC cross-site (ciclo 80/20 v5.1)

**Atualizado:** 2026-12-15 · **session_title:** `Flora - fix cookie state cross-site OIDC` · **session_id:** `orch-20261215T1520-oidc-cookie-fix` · **Alvo:** worktree `oidc-cookie-fix`, branch `fix/oidc-state-cookie-cross-site` (base `github/dev@2738d1616`)

## Bloco 5 — decisão 80/20 (antes da implementação)

- **Candidato:** `OIDC-COOKIE` (CORREÇÃO) — `SameSite=None` condicional ao modo `Secure` no cookie `flora_oidc_state`.
- **Consumidor:** operador em login SSO staging — hoje o callback morre antes do exchange (`/login?error=exchange_failed` `[EV]`) porque `qzz.io` está na Public Suffix List e o cookie `Lax` não atravessa web→API cross-site.
- **Placar:** impacto 5 × confiança 4 × fechamento 3 × esforço⁻¹ 5 × risco⁻¹ 4 = **1200**.
- **DoD:** testes unitários secure/insecure/cleared verdes; fmt/clippy limpos no escopo; tríade (CI head exato + roteiro `.specify/bugs/oidc-state-cookie-cross-site/test.md` + ACR independente) antes do merge em `dev`. Contrato `SameSite=Lax` sob HTTP default permanece válido sem edição.
- **Abertura `[EV]`:** `dev@2738d1616` = `github/dev`; discovery/envs de staging validadas e aplicadas no painel (inventário 49573327051); próxima hipótese sequencial (auth method Basic vs `client_secret_post`) tratada no painel em paralelo, não neste diff.
- **Fora de escopo:** trocar o método de credencial no código, produção, gates 2–4.

---

# STATE — sessão 2026-12-15 — fix OIDC client_id numérico (ciclo 80/20 v5.1)

**Atualizado:** 2026-12-15 · **session_title:** `Flora - fix OIDC client_id numérico (Figment)` · **session_id:** `orch-20261215T1435-oidc-numeric-fix` · **Alvo:** worktree `oidc-numeric-fix`, branch `fix/oidc-numeric-client-id` (base `github/dev@e1771635b`)

## Bloco 5 — decisão 80/20 (antes da implementação)

- **Candidato:** `OIDC-NUMERIC` (CORREÇÃO) — desserialização tolerante número→string em `OidcConfig::client_id`/`client_secret`.
- **Consumidor:** operador ligando o IdP real em staging — hoje o container nem sobe (rollback do Coolify `[EV]` 2026-12-15T10:31Z porque o Figment lê o client_id só-dígitos do Zitadel como `unsigned int`).
- **Placar:** impacto 5 × confiança 5 × fechamento 4 × esforço⁻¹ 5 × risco⁻¹ 5 = **2500** (destrava o Item 2 do fechamento do Seed, já com credenciais validadas no cofre e discovery ao vivo).
- **DoD:** testes unitários numérico→string e string-verbatim verdes em `flora-core`; fmt/clippy escopo limpos; tríade (CI verde no head exato + roteiro em `.specify/bugs/oidc-numeric-client-id/test.md` + ACR independente) antes do merge em `dev`.
- **Abertura `[EV]`:** `dev@e1771635b` = `github/dev`, 0 PRs abertos; checkout principal com paths alheios modificados (`AGENTS.md`, `ROADMAP.md`, `OBJETIVO.md`, `Cargo.lock`) preservados intocados; credenciais Zitadel validadas por metadados+discovery sem leitura de valores no chat.
- **Fora de escopo:** aplicar envs (painel do operador), produção (autorização separada), gates 2–4 do ADR-0008, spec 191.

---

# STATE — sessão 2026-12-15 — emenda ADR-0008 Zitadel Cloud FREE (ciclo 80/20 v5.1)

**Atualizado:** 2026-12-15 · **session_title:** `Flora - emenda ADR-0008 Zitadel Cloud FREE` · **session_id:** `orch-20261215T1145-adr8-emenda` · **Alvo:** worktree `adr8-emenda`, branch `docs/adr-0008-cloud-free-emenda` (base `github/dev@446ef8917`)

## Bloco 5 — decisão 80/20 (antes da implementação)

- **Candidato:** `ADR8-EMENDA` (GOVERNANÇA) — emenda append-only ao ADR-0008: gate 1 satisfeito por Zitadel Cloud FREE no Seed, gates 2–4 intactos.
- **Filtro de consumidor:** operador provisionando o IdP e o próximo ciclo de configuração OIDC leriam o gate 1 como "self-hosted obrigatório" — falso face à decisão registrada (ledger do Flora, 2026-12-13T12:28:09Z).
- **Placar** (`impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`): 3×5×2×5×5 = **750**. Spec 191 (UI de troca forçada) ranqueia abaixo neste ciclo: `tasks.md` integralmente desmarcado contra o backend v1 já entregue no ciclo 209 (baseline stale — refresh read-only é pré-condição, candidato do próximo ciclo).
- **DoD:** diff somente aditivo no ADR (texto original byte-intacto); afirmações runtime conferidas em `flora-api/src/oidc.rs`; oráculo PASS; tríade (CI verde no head exato + roteiro de conferência + ACR independente) antes do merge em `dev`.
- **Abertura `[EV]`:** Flora limpo `dev@446ef8917` = `github/dev`; `main@7c8f3e9da`; 0 PRs abertos; ledger herdado das sessões NC3-DIAG/webhook encerradas; rotação de webhooks segue no INBOX Autonoma (#520 mergeado) como pendência do operador — não depende deste ciclo.
- **Fora de escopo:** provisionar Zitadel, depositar envs, tocar código OIDC, gates 2–4, spec 191.

---

# STATE — sessão 2026-12-15 — NC-3 diagnóstico inventário Coolify (ciclo 80/20 v5.1)

**Atualizado:** 2026-12-15 · **session_title:** `Flora - NC-3 diagnóstico inventário Coolify` · **session_id:** `orch-20261215T0430-nc3-inventory` · **Alvo:** worktree `nc3-inventory`, branch `fix/coolify-inventory-diagnosis` (base `github/dev@03a51df82`)

## Bloco 5 — decisão 80/20 (antes da implementação)

- **Candidato:** `NC3-DIAG` (IMPLEMENTAÇÃO, observabilidade operacional) — estender o workflow read-only `coolify-inventory.yml` com `uuid`/`build_pack`/`docker_registry_image_tag`, deployments por app e **nomes** de envs (sem valores).
- **Filtro de consumidor:** SWE/operador + agente precisam decidir, com `[EV]`, a causa do webhook 404 (run `49462187062`) e as tags dos apps `(GHCR)` para fechar a prova de Pull da NC-3; hoje só abrem o painel ou não decidem.
- **Placar** (`impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`): 4×5×3×5×5 = **1500**. Zitadel (credencial externa do SWE) e carga `[EV]` (`docker stats` no host) têm consumidor real, mas fechamento 0 por bloqueio de capacidade/autorização — ficam escalados, não executáveis neste ciclo.
- **DoD:** filtros jq provados em fixture sintética; `check_deploy_workflows.py` + oráculo PASS; run vivo do inventário na branch com uuids/tags/deployments/env-names dos 4 apps; tríade (CI verde no head exato + este roteiro + ACR independente) antes do merge em `dev`.
- **Abertura `[EV]`:** checkout limpo `dev@03a51df82` = `github/dev`; `main@7c8f3e9da`; 0 PRs abertos; sem stash; worktrees `impl/*` preservadas intocadas; INBOX Autonoma (triagem Flora) com itens 1–2 já concluídos em 2026-12-14 (B3 + flip) — adendo de disposição ao fechar.
- **Fora de escopo:** deploy por agente, merge em `main`, rotação de segredo de webhook, env de painel (staging web sem `FLORA_API_BASE_URL` — `[EV]` por `config.js` com fallback `localhost:3000`; correção é ato do operador no painel).

---

# STATE — sessão 2026-12-12AJ (ciclo 231 — prep SECURITY DEFINER p/ ADR-0006, spec 213)

**Atualizado:** 2026-12-12T21:44Z · **session_title:** `Flora - preparação SECURITY DEFINER p/ RLS (ciclo 231)` · **session_id:** `orch-20261212T2144-231-secdef-prep` · **Alvo:** worktree `231-secdef-prep` (base `github/dev@98f642b56b`, spec 213)

## Bloco 5 — decisão (antes do Bloco 6)

- **Critério:** `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador **3125**.
- **Candidato:** `SECDEF-231a` (IMPLEMENTAÇÃO-prep) — migration com 7 funções `SECURITY DEFINER` (role dedicado `flora_secdef` BYPASSRLS) para os lookups pré-tenant + rewiring dos métodos pool + contrato sob `SET LOCAL ROLE` sem GUC; flip de pool segue Tier-4/SWE. Pontuação: 4 × 3 × 2 × 2 × 2 = **96/3125**.
- **Consumidor nomeado:** SE/operador executando o passo 2 do ADR-0006 (flip para `flora_app`), hoje bloqueado por esses lookups.
- **Comando de prova:** legs `tenant_isolation` (10) + `auth` (34) verdes em PG18 fresco; workspace/clippy; oráculo PASS (167).
- **DoD:** spec 213 assess `go`; contrato prova funções sob role sem GUC (direto=0 linhas, owner definer, negação sem grant); tríade no PR.
- **Abertura:** #850 MERGED pelo SWE 20:25:02Z (229 em produção); 0 PRs abertos; sem sessões concorrentes (rt004b encerrada); preservadas intocadas.
- **Fora por placar/teto:** auditoria persistida 72; cursor tupla 72; GOV sem candidato que passe o filtro (agregador/cargo-vet = Tier-4/SE).

---

# STATE — sessão 2026-12-12AI (ciclo 230 — races catch-up×load-older em DMs, spec 212)

**Atualizado:** 2026-12-12T20:27Z · **session_title:** `Flora - races catch-up×load-older em DMs (ciclo 230)` · **session_id:** `orch-20261212T2025-230-dm-race-hardening` · **Alvo:** worktree `230-dm-race-hardening` (base `github/dev@98f642b56b`, spec 212)

## Bloco 5 — decisão (antes do Bloco 6)

- **Critério:** `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador **3125**.
- **Candidato:** `DM-RACE-230a` (CORREÇÃO) — exclusão mútua catch-up×load-older com deferimento+re-disparo, drenagem pós-tick dos buffers com ressync de preview, e compensação de scroll no banner de erro. Pontuação: 2 × 4 × 1 × 4 × 4 = **128/3125**.
- **Consumidor nomeado:** usuário de DM que reconecta o WS (catch-up) enquanto carrega mensagens antigas.
- **Comando de prova:** bun check/lint/unit server/build verdes + inspeção estrutural das janelas fechadas (races são timing-dependent; prova automatizada de corrida real fica `[NV]`); oráculo intacto (sem diff Rust).
- **DoD:** spec 212 assess `go`; tríade no PR; screenshots N/A justificado (fluxo normal inalterado; correção é de timing).
- **Abertura:** #850 MERGED pelo SWE 20:25:02Z (229 em produção); 0 PRs abertos; sessão `rt004b` encerrada (commits em `dev`); preservadas intocadas.
- **Fora por placar/teto:** prep SECURITY DEFINER 96; auditoria 72; cursor tupla 72; GOV sem candidato que passe o filtro (agregador/cargo-vet = Tier-4/SE).

---

# STATE — sessão 2026-12-12AH (ciclo 229 — hardening da claim IdP, spec 211)

**Atualizado:** 2026-12-12T19:08Z · **session_title:** `Flora - hardening da claim IdP (ciclo 229)` · **session_id:** `orch-20261212T1907-229-idp-claim-hardening` · **Alvo:** worktree `229-idp-claim-hardening` (base `github/dev@3643cb9f92`, spec 211)

## Bloco 5 — decisão (antes do Bloco 6)

- **Critério:** `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador **3125**.
- **Candidato:** `ADV-229a` (CORREÇÃO) — fecha os 4 advisories determinísticos da ACR do 227: assert da sessão no contrato claim-ausente, contrato da fase não-mapeada, rejeição de nomes reservados de claim no `validate()`, e `login()` limpa `workspaceId`. Pontuação: 2 × 5 × 1 × 5 × 4 = **200/3125**.
- **Consumidor nomeado:** operador habilitando `FLORA_OIDC__IDP_ORG_CLAIM` (misconfig falha no startup) e qualquer usuário trocando de sessão/org.
- **Comando de prova:** units de config novas + leg `auth` 34/34 em PG18 fresco + unit `AuthState` no projeto `server`; clippy/workspace; oráculo PASS (166, pisos inalterados).
- **DoD:** spec 211 assess `go`; tríade no PR; nenhum comportamento bem-sucedido muda.
- **Abertura:** #846 MERGED pelo SWE 19:07:25Z (228 em produção); 0 PRs abertos; sessão concorrente `rt004b-flip` sem heartbeat no ledger e paths disjuntos (bugs/d15) — preservada intocada; `impl/*` preservadas.
- **Fora por placar/teto:** races catch-up×load-older 128; prep SECURITY DEFINER 96; auditoria 72; cursor tupla 72; GOV vedado até o ciclo 230 (último GOV=225).

---

# STATE — sessão 2026-12-12AG (ciclo 228 — harness de carga Seed, spec 210)

**Atualizado:** 2026-12-12T17:50Z · **session_title:** `Flora - harness de carga Seed (ciclo 228)` · **session_id:** `orch-20261212T1749-228-seed-load-harness` · **Alvo:** worktree `228-seed-load-harness` (base `github/dev@f345e2164d`, spec 210)

## Bloco 5 — decisão (antes do Bloco 6)

- **Critério:** `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador **3125**.
- **Candidato:** `LOAD-228a` (IMPLEMENTAÇÃO) — harness k6 executável extraído do desenho 031 (§5.6 + thresholds A1/A2) com runner fail-closed (ALLOW_LOAD, recusa de produção, caps, token só por env) + runbook; corrida real `[NV]` escalada. Pontuação: 3 × 3 × 2 × 4 × 5 = **360/3125**.
- **Consumidor nomeado:** SWE/operador executando a validação 2 vCPU/4 GB do pacote "Fechar o Seed".
- **Comando de prova:** sondas locais das recusas + corrida com k6-stub (args/env/arquivo); `bash -n`/`node --check`; path-policy + oráculo verdes; execução real só com host 2/4 + gerador off-box (comando no runbook).
- **DoD:** script+runner+runbook versionados; recusas provadas; tríade no PR; screenshots N/A (sem superfície de usuário).
- **Abertura:** #843 MERGED pelo SWE 17:40:49Z (227 em produção, probes 200); 0 PRs abertos; `main`/`dev` divergiram em `f345e2164d` (reconciliação cabe ao fechamento); preservadas intocadas.
- **Fora por placar/teto:** prep SECURITY DEFINER 96 (risco alto, flip Tier 4); races catch-up×load-older 128; auditoria 72; cursor tupla 72; GOV vedado (último 225).

---

# STATE — sessão 2026-12-12AF (ciclo 227 — fiação IdP→tenant, spec 209)

**Atualizado:** 2026-12-12T16:27Z · **session_title:** `Flora - fiação IdP→tenant (ciclo 227)` · **session_id:** `orch-20261212T1627-227-idp-tenant` · **Alvo:** worktree `227-idp-tenant` (base `github/dev@726a3d7273`, spec 209)

## Bloco 5 — decisão (antes do Bloco 6)

- **Critério:** `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador **3125**.
- **Candidato:** `IDP-227a` (IMPLEMENTAÇÃO) — claim de organização configurável no ID token verificado (default off); callback resolve `idp_org_id`→tenant somente com membership no DB e emite sessão já org-scoped; fallback nil idêntico ao atual. Pontuação: 4 × 3 × 4 × 3 × 3 = **432/3125**.
- **Consumidor nomeado:** usuário de IdP externo (ex.: Zitadel) com org já mapeada em Flora — login direto na org, sem tela de seleção.
- **Comando de prova:** leg `auth` 34/34 em PG18 fresco (3 contratos novos: mapeado+membro resolve, sem membership ⇒ nil, claim ausente ⇒ nil) + units do extractor; clippy/workspace; frontend check/lint/unit/build; oráculo PASS (166).
- **DoD:** spec 209 assess `go`; tríade no PR; screenshots N/A justificado (sem superfície visual nova).
- **Abertura:** #839 OPEN/GREEN na fila do SWE (drenagem §3.3 cumprida, sem babysitter — terminal verde já escalado); 0 PRs p/ `dev`; preservadas `impl/*` intocadas; checkout compartilhado sujo só com paths de tarefas anteriores do operador (fora deste ciclo).
- **Fora por placar/teto:** harness de carga 360 (validação `[NV]` sem host 2vCPU/4GB); GOV vedado (último GOV=225, teto 1/5); races catch-up×load-older 128; auditoria persistida 72; cursor tupla 72. Tier 4 do pacote (tag, flip RLS, envs prod, IdP real) segue escalado.
- **Fechamento local [EV]:** legs tenant_isolation 10/10 + auth 34/34 em PG18 fresco (contrato secdef verde: sem GUC diretos=0, funções resolvem, owner conferido); clippy/workspace/oráculo 167 verdes. Incidentes: SELECT * nas SETOF (ordem física) + GRANT SELECT ao definer nos 3 lugares. Aguardando PR→tríade (CI no head exato + ACR).
- **Fechamento local [EV]:** frontend completo verde (check 0/0, lint, unit 159, build), oráculo 166 + path-policy PASS (diff só frontend). Screenshots N/A justificado (correção é de timing sob concorrência). Aguardando PR→tríade (CI no head exato + ACR).
- **Fechamento local [EV]:** leg auth 34/34 (contrato estendido verde), workspace 215 passed (units de validate novas), clippy RC=0, oráculo 166 inalterado, frontend 159 + check/lint/build. Incidente: tmpfs /tmp a 100% durante a escrita dos artefatos (liberado por sessão concorrente) — rodada refeita limpa, sem evidência de rodada abortada. Aguardando PR→tríade (CI no head exato + ACR).
- **Fechamento local [EV]:** sondas verdes (recusas rc=2 ×5, stub rc=0 com arquivo/envs, exit 99 propagado, token fora do stdout), sintaxe OK, path-policy PASS, oráculo PASS (166). Nenhum Rust/frontend tocado. Aguardando PR→tríade (CI no head exato + ACR).
- **Fechamento local [EV]:** leg auth 34/34 (77s, PG18 fresco), clippy RC=0 após extração verbatim de `resolve_oidc_user`, workspace 212 passed, oráculo 166, frontend 158 + check/lint/build. Premissa corrigida: pisos auth já eram 31 em HEAD (reconciliação #838) — lockstep 31→34. Screenshots N/A justificado (sem superfície visual; consequência provada por contrato). Aguardando PR→tríade (CI no head exato + ACR).

---

# STATE — sessão 2026-12-12AE (ciclo 226 — paginação backward de DMs, spec 208)

**Atualizado:** 2026-12-12T13:44Z · **session_title:** `Flora - paginação backward de DMs (ciclo 226)` · **session_id:** `orch-20261212T1340-seed-closure` · **Alvo:** worktree `226-dm-before` (base `github/dev@3609a901a4`, spec 208)

## Bloco 5 — decisão (antes do Bloco 6)

- **Critério:** `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador **3125**.
- **Candidato:** `DM-226a` (IMPLEMENTAÇÃO) — cursor `before` espelhando `after` na listagem de DMs + botão "carregar antigas" com scroll preservado. Pontuação: 3 × 5 × 3 × 4 × 4 = **720/3125** (maior autônomo do pacote Seed).
- **Consumidor nomeado:** membro da org em DM com >50 mensagens (hoje o histórico além das últimas 50 é inalcançável pela UI `[EV]` `github/dev`).
- **Comando de prova:** leg `dms` 25/25 em PG18 fresco (contrato novo de caminhada backward + 422s + 403); fmt/clippy/workspace; frontend check/lint/unit/build; gate oracle PASS (163).
- **DoD:** spec 208 assess `go`; tríade no PR (CI verde no head exato, evidência, ACR); capturas antes/depois headless.
- **Abertura:** 0 PRs; drenagem vazia; 225 ativo intocado (spec 207 dela; esta é 208); impl/*+visual preservadas. Tier 4 do pacote Seed (tag, flip RLS, envs prod, IdP real) escalado ao SWE — nunca simulado.
- **Fora por placar:** IdP→tenant 192 (claim `[NV]`), carga 192 (host externo `[NV]`), SECURITY DEFINER prep 90 (risco/ADR-0006), auditoria persistida 144.
- **Fechamento local [EV]:** leg dms 25/25 (2 rodadas), clippy RC=0 após fixes de doc/helper, workspace 211 passed, oráculo 163, frontend 158 + check/lint/build; capturas pareadas headless inspecionadas (base vs head, MD5/marcadores conferidos). Aguardando PR→tríade (CI no head exato + ACR).

---

# STATE — sessão 2026-12-12AE (ciclo 225 — axe nas variantes ?error= do login, spec 207)

**Atualizado:** 2026-12-12T12:50-14:00 · **session_title:** `flora - axe nas variantes de erro do login (ciclo 225)` · **session_id:** `orch-20261212T1250-225-axe-login-error` · **Alvo:** worktree `225-axe-login-error` (base `github/dev@3609a901a`, spec 207)

## Bloco 5 — decisão (antes do Bloco 6)

- **Critério:** `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador **3125**.
- **Candidato:** `GOV-225a` (GOVERNANÇA) — fecha a lacuna de cobertura nomeada nos ciclos 220/223: as mensagens `/login?error=` (spec 213) nunca foram auditadas; caso sessionless novo no spec tardio de axe existente. Pontuação: 3 × 5 × 2 × 4 × 5 = **600/3125**. Teto 1 GOV/5 respeitado (último GOV = ciclo 220; distância 5).
- **Consumidor nomeado:** a alegação WCAG 2.2 AA zero-violations das rotas de senha/login (specs 196/202) e quem depende dela (CI advisory e2e-browser).
- **Comando de prova:** e2e local do arquivo **5 passed** (setup + 4 casos; as duas variantes com "sem achados"); lint/check PASS; oráculo PASS (162).
- **DoD:** spec 207 assess `go`; tríade no PR.
- **Abertura:** zero PRs; #836 MERGED pelo SWE (12:46:11Z, `main=13d9a8d4c3` — ciclo 224 em produção); prod `ok=true` 7/7 [EV]; tags 0; preservadas intocadas; sessão paralela do ciclo 226 com paths disjuntos no ledger. Reconciliação cabe ao §7 pós-merge.

---

# STATE — sessão 2026-12-12AD (ciclo 224 — responsável no import CSV, spec 206)

**Atualizado:** 2026-12-12T11:08-12:00 · **session_title:** `flora - responsável no import CSV pela UI (ciclo 224)` · **session_id:** `orch-20261212T1108-224-import-csv-assignee` · **Alvo:** worktree `224-import-csv-assignee` (base `github/dev@ad3660398`, spec 206)

## Bloco 5 — decisão (antes do Bloco 6)

- **Critério:** `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador **3125**.
- **Candidato:** `CSV-224a` (IMPLEMENTAÇÃO) — fecha a assimetria JSON×CSV da spec 205: campo opcional `assignee_id` no multipart do import CSV (default das linhas sem coluna, guardas/notify da spec 204 herdados) + UI anexa o seletor existente ao FormData. Pontuação: 3 × 5 × 2 × 4 × 4 = **480/3125**.
- **Consumidor nomeado:** quem importa CSV pela tela sem a coluna (planilha simples) e precisa atribuir em lote.
- **Comando de prova:** leg tasks **14/14** (fases novas: form persiste, inválido 422 sem criar); workspace/clippy/oráculo PASS (162); bun check/lint/unit 157/build PASS; e2e local 4 passed com assert no banco + captura depois inspecionada.
- **DoD:** spec 206 assess `go`; tríade no PR; screenshots antes/depois.
- **Fora por placar/teto:** persistência de auditoria 144/3125 (migração+RLS+endpoint+churn de piso — ciclo futuro); GOV axe `?error=` vedado pelo teto 1/5 até o 225.
- **Abertura:** zero PRs; #833 MERGED pelo SWE (11:06:45Z, `main=ba31c7927` — ciclo 223 em produção); prod `ok=true` 7/7 [EV]; preservadas intocadas. Reconciliação cabe ao §7 pós-merge.

---

# STATE — sessão 2026-12-12AC (ciclo 223 — responsável no import pela UI, spec 205)

**Atualizado:** 2026-12-12T05:06-06:30 · **session_title:** `flora - responsável no import pela UI (ciclo 223)` · **session_id:** `orch-20261212T0506-223-import-assignee-ui` · **Alvo:** worktree `223-import-assignee-ui` (base `github/dev@e7c4d8837`, spec 205)

## Bloco 5 — decisão (antes do Bloco 6)

- **Critério:** `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador **3125**.
- **Candidato:** `IMP-223a` (IMPLEMENTAÇÃO) — fecha o `[NV]` "UI para informar o campo" da spec 204: seletor de responsável no import JSON da página de tarefas reusando `assigneeOptions`/`fetchOrganizationMembers`; helper puro injeta só onde falta a chave. Pontuação: 3 × 4 × 3 × 4 × 4 = **576/3125** (maior da abertura).
- **Consumidor nomeado:** quem importa tarefas pela tela (superfície do ciclo 217) e precisa atribuir em lote sem editar o arquivo JSON.
- **Comando de prova:** unit server **157** (helper 4 casos) + e2e `workspace-import-json` **3 passed** no stack local real (asserts no banco: injeta Alice, preserva `null` explícito) + captura depois inspecionada; oráculo 162 intacto.
- **DoD:** spec 205 assess `go`; tríade no PR; screenshots antes/depois versionados.
- **Mortos na inspeção:** paridade de export (o CSV já emite `assignee_id` [EV]); axe `?error=` é GOV — teto 1/5 (último GOV=220) adia para ≥225; OTLP/streaming com placares menores.
- **Abertura:** zero PRs p/ `dev`; #830 MERGED pelo SWE entre ciclos (05:37:28Z, `main=eaa36bd10` — ciclo 222 em produção); prod `ok=true` 7/7 pós-deploy [EV]; delta de INBOX já dispositionado; preservadas intocadas. Reconciliação cabe ao §7 pós-merge.

---

# STATE — sessão 2026-12-12AB (ciclo 222 — assignee_id no import de tarefas, spec 204)

**Atualizado:** 2026-12-12T03:18-04:00 · **session_title:** `flora - assignee_id no import de tarefas (ciclo 222)` · **session_id:** `orch-20261212T0318-222-import-assignee` · **Alvo:** worktree `222-import-assignee` (base `github/dev@ead96c25c`, spec 204)

## Bloco 5 — decisão (antes do Bloco 6)

- **Critério:** `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador **3125**.
- **Candidato:** `ASSIGNEE-222a` (IMPLEMENTAÇÃO) — fecha o follow-up da spec 198: campo `assignee_id` opcional no import CSV+JSON com os guardas do create (org + TASK_ASSIGN deduplicados) e notify best-effort. Pontuação: 3 × 4 × 2 × 3 × 3 = **216/3125**.
- **Consumidor nomeado:** quem importa tarefas em bulk preservando o responsável (paridade com o create unitário).
- **Comando de prova:** leg `tasks` **14/14** em PG18 fresco (asserts estendidos nos dois formatos; piso intacto em 14/162); workspace test exit 0; clippy/fmt/oráculo PASS.
- **DoD:** spec 204 com assess `go`; contrato nos dois formatos; tríade no PR.
- **Abertura:** zero PRs abertos; #827 MERGED pelo SWE entre ciclos (2026-12-12T03:17:20Z, `main=f1bb7e3b7` — ciclo 221 em produção); prod `ok=true` 7/7 [EV] em retry (web_root 0 transitório pós-merge na 1ª sonda); delta de INBOX (hub-light + rotação Cloudflare) classificado dono alheio/SWE Tier 4 com adendo na triagem, sem leitura de cofre; preservadas intocadas. Reconciliação cabe ao §7 pós-merge.

---

# STATE — sessão 2026-12-12AA (ciclo 221 — aviso de sessões encerradas na troca de senha, spec 203)

**Atualizado:** 2026-12-12T01:59-04:00 · **session_title:** `flora - aviso de sessões encerradas na troca de senha (ciclo 221)` · **session_id:** `orch-20261212T0159-221-revoked-notice-ui` · **Alvo:** worktree `221-revoked-notice-ui` (base `github/dev@ead96c25c`, spec 203)

## Bloco 5 — decisão (antes do Bloco 6)

- **Critério:** `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador **3125**.
- **Candidato:** `REVOKEDUI-221a` (IMPLEMENTAÇÃO) — exibir `revoked_sessions` (spec 197) no sucesso da troca em settings: form repassa a contagem ao `onsuccess`, settings formata a mensagem com o N; forçada ignora o argumento. Pontuação: 2 × 5 × 1 × 4 × 5 = **200/3125**. Derrotados: import com `assignee_id` (96 — paridade só do payload, sem consumidor novo), persistência de auditoria (infra maior, sem demanda de consulta provada).
- **Consumidor nomeado:** usuário que troca a senha com outras sessões vivas (vê o efeito de segurança da spec 193).
- **Comando de prova:** unit client **33/33** (com/sem contagem) + server 153; e2e novo **2 passed** com aviso real de revoked=1 e screenshot antes/depois versionado.
- **DoD:** spec 203 com assess `go`; contrato intacto; tríade no PR com imagens embutidas (regra 218/219).
- **Abertura:** zero PRs abertos; #819 MERGED pelo SWE entre ciclos (2026-12-12T00:44:19Z, `main=8c155dd39`); prod `ok=true` 7/7 [EV] na 1ª sonda; delta de INBOX (tirateima flake/logs) classificado dono alheio/SWE Tier 4 com adendo na triagem da Autonoma; preservadas intocadas. Reconciliação cabe ao §7 pós-merge.

---

# STATE — sessão 2026-12-12Z (ciclo 220 — axe do login público e do dark mode, spec 202)

**Atualizado:** 2026-12-12T00:46-04:00 · **session_title:** `flora - axe do login público e do dark mode (ciclo 220)` · **session_id:** `orch-20261212T0046-220-login-dark-axe` · **Alvo:** worktree `220-login-dark-axe` (base `github/dev@73ea0be95`, spec 202)

## Bloco 5 — decisão (antes do Bloco 6)

- **Critério:** `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador **3125**.
- **Candidato:** `AXE2-220a` (GOVERNANÇA, falso-negativo demonstrável) — estender `password-routes-a11y.e2e.ts` com login público (contexto sem sessão) e variantes dark (forçada + seção Senha) via `enableDarkMode` do seed-flow. Pontuação: 2 × 5 × 2 × 4 × 5 = **400/3125**. Teto GOV ok (último GOV no ciclo 214).
- **Consumidor nomeado:** o gate de a11y do projeto (padrão zero-achados) sobre as últimas superfícies de auth/tema fora dele.
- **Comando de prova:** `bun run test:e2e -- password-routes-a11y` local **6 passed** com 5 anotações `wcag-axe` limpas; unit 153/32 reexecutados.
- **DoD:** spec 202 com assess `go`; zero violações nas 5 auditorias; tríade no PR.
- **Abertura:** zero PRs abertos; #819 MERGED pelo SWE entre ciclos (2026-12-12T00:44:19Z, `main=8c155dd39` — pacote 217+218+219 em produção); prod `ok=true` 7/7 [EV] em retry (web_root 0 transitório na 1ª sonda pós-merge); INBOX sem delta; preservadas intocadas. Reconciliação cabe ao §7 pós-merge.

---

# STATE — sessão 2026-12-12Y (ciclo 219 — URLs raw obrigatórias nos embeds de screenshot, spec 201)

**Atualizado:** 2026-12-12T00:24-04:00 · **session_title:** `flora - URLs raw obrigatórias nos embeds de screenshot (ciclo 219)` · **session_id:** `orch-20261212T0024-219-raw-screenshot-urls` · **Alvo:** worktree `219-raw-screenshot-urls` (base `github/dev@9660de684`, spec 201)

## Bloco 5 — decisão (antes do Bloco 6)

- **Incidente:** embeds `blob/<branch>/…` no #819 retornaram 404 como imagem — o servidor entrega `text/html` para blob e `image/png` para `raw.githubusercontent.com` (verificado por `curl -sI` nos dois formatos [EV]).
- **Correção ao vivo já aplicada:** URLs migradas para raw no #819 (2), #820 (10) e comentários #795/#804/#807/#817 — todas `200 image/png` nas amostras.
- **Este ciclo:** emendar o bullet do ciclo 218 no `AGENTS.md` para prescrever a forma raw e proibir blob, registrando a razão. Candidato `RAW-219a` CORREÇÃO, 3 × 5 × 3 × 5 × 5 = **1125/3125** (impacto pela visibilidade do defeito no PR de promoção; confiança total — diagnóstico por curl).

---

# STATE — sessão 2026-12-11X (ciclo 218 — screenshots antes/depois obrigatórios em PRs de UI, spec 200)

**Atualizado:** 2026-12-11T23:42-04:00 · **session_title:** `flora - screenshots antes/depois nos PRs de UI (ciclo 218)` · **session_id:** `orch-20261211T2342-218-pr-screenshots` · **Alvo:** worktree `218-pr-screenshots` (base `github/dev@66083c96d`, spec 200)

## Bloco 5 — decisão (antes do Bloco 6)

- **Critério:** `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador **3125**.
- **Candidato:** `SHOTS-218a` (CORREÇÃO de processo/evidência, instrução direta do operador) — versionar pares antes/depois dos ciclos de UI 210/212/213/217 em `validations/<slug>/captures/`, embutir no PR e registrar a regra obrigatória no AGENTS.md. Pontuação: 3 × 5 × 3 × 4 × 5 = **900/3125**.
- **Consumidor nomeado:** revisor/SWE conferindo mudanças visuais a partir do PR (hoje as capturas vivem só em `/tmp`).
- **Comando de prova:** script de captura Playwright (build atual + pré-217) com asserts de presença/ausência das superfícies; PNGs conferidos visualmente; comentários pós-merge nos PRs antigos.
- **DoD:** spec 200 com assess `go`; 10 PNGs versionados; regra no AGENTS.md; tríade no PR.
- **Abertura:** #819 OPEN na fila do SWE (drenado intocado; `dev` já contém a `main` via #818); ledger 217 `done`+escalação; preservadas intocadas.

---

# STATE — sessão 2026-12-11W (ciclo 217 — UI de importação de tarefas em JSON, spec 199)

**Atualizado:** 2026-12-11T21:58-04:00 · **session_title:** `flora - UI de importação de tarefas em JSON (ciclo 217)` · **session_id:** `orch-20261211T2158-217-tasks-import-ui` · **Alvo:** worktree `217-tasks-import-ui` (base `github/dev@9f2b96e81`, spec 199)

## Bloco 5 — decisão (antes do Bloco 6)

- **Critério:** `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador **3125**.
- **Candidato:** `IMPORTUI-217a` (IMPLEMENTAÇÃO) — fecha o follow-up nomeado da spec 198: botão/input/handler "Importar JSON" na página de tarefas espelhando o fluxo CSV (resumo + erros por item + reload), com e2e real de importação parcial. Pontuação: 3 × 4 × 2 × 3 × 4 = **288/3125**.
- **Consumidor nomeado:** usuário comum importando tarefas de um arquivo JSON sem cliente HTTP.
- **Comando de prova:** e2e novo **2 passed** local (resumo pt-BR + `L2` + card no board, screenshot conferido); unit 153/32; check/lint/build PASS.
- **DoD:** spec 199 com assess `go`; fluxo feliz provado no browser contra o endpoint real; tríade no PR.
- **Abertura:** zero PRs abertos; #816 MERGED pelo SWE entre ciclos (2026-12-11T21:57:24Z, `main=ef22bc399` — ciclo 216 em produção); prod `ok=true` 7/7 [EV] na 1ª sonda; INBOX sem delta; preservadas intocadas. Reconciliação cabe ao §7 pós-merge.

---

# STATE — sessão 2026-12-11V (ciclo 216 — importação de tarefas em JSON, spec 198)

**Atualizado:** 2026-12-11T20:52-04:00 · **session_title:** `flora - importação de tarefas via JSON (ciclo 216)` · **session_id:** `orch-20261211T2052-216-tasks-import` · **Alvo:** worktree `216-tasks-import` (base `github/dev@c98030e8f`, spec 198)

## Bloco 5 — decisão (antes do Bloco 6)

- **Critério:** `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador **3125**.
- **Candidato:** `IMPORT-216a` (IMPLEMENTAÇÃO) — `POST /tasks/import/json` espelhando a semântica do import CSV existente (validação extraída p/ `validate_import_row` compartilhado, mesmos guardas/tx/resumo). Pontuação: 3 × 3 × 3 × 2 × 3 = **162/3125** (re-pontuado após a pesquisa revelar o CSV pronto). Derrotados: axe login/dark (GOV bloqueado pelo teto após o 214), export streaming (54), tuning de timeout do e2e (1 outlier em medianas ~11m).
- **Consumidor nomeado:** clientes de API/scripts que criam tarefas em bulk sem montar multipart CSV.
- **Comando de prova:** leg `tasks` **14/14** em PG18 fresco (novo JSON + CSV intacto); workspace test exit 0; clippy/fmt/oráculo PASS (**162**, piso tasks 13→14).
- **DoD:** spec 198 com assess `go`; contrato nos dois formatos; tríade no PR. UI de import = follow-up registrado.
- **Abertura:** zero PRs abertos; #812 MERGED pelo SWE entre ciclos (2026-12-11T20:50:12Z, `main=6706a300b`, promoção combinada 214+215 no ar); prod `ok=true` 7/7 [EV] em retry; INBOX sem delta; preservadas intocadas. Reconciliação cabe ao §7 pós-merge.

---

# STATE — sessão 2026-12-11U (ciclo 215 — eventos de auditoria de autenticação, spec 197)

**Atualizado:** 2026-12-11T20:12-04:00 · **session_title:** `flora - auditoria de eventos de autenticação (ciclo 215)` · **session_id:** `orch-20261211T2012-215-auth-audit` · **Alvo:** worktree `215-auth-audit` (base `github/dev@86bcb2b99`, spec 197)

## Bloco 5 — decisão (antes do Bloco 6)

- **Critério:** `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador **3125**.
- **Candidato:** `AUDIT-215a` (IMPLEMENTAÇÃO) — eventos estruturados de auditoria no login por senha (sucesso + motivo interno da falha, resposta 401 inalterada) e na troca de senha (contagem de revogadas + `was_forced`), com campo aditivo `revoked_sessions`. Pontuação: 3 × 5 × 2 × 5 × 5 = **750/3125**. Derrotados: import JSON (162 — ciclo próprio), axe login/dark (GOV bloqueado pelo teto após o 214), tuning de timeout do e2e (1 cancelamento isolado em medianas ~11m; sem base e adjacente a enfraquecimento proibido).
- **Consumidor nomeado:** operador/SE diagnosticando eventos de segurança de conta (matéria-prima p/ o OTLP futuro do ROADMAP).
- **Comando de prova:** leg `auth` **31/31** em PG18 fresco com assert novo `revoked_sessions == 1`; workspace test exit 0; clippy/fmt/oráculo PASS (**161**, piso intacto).
- **DoD:** spec 197 com assess `go`; contrato estendido; tríade no PR. Persistência/OTLP e UI da contagem = follow-ups registrados.
- **Abertura:** #812 OPEN drenado como fila do SWE intocada (required verdes no head; advisory e2e cancelado por timeout sem step falho — nota factual já postada no PR); zero PRs para `dev/`; prod `ok=true` 7/7 [EV] em retry; INBOX sem delta; preservadas intocadas. Reconciliação cabe ao §7 pós-merge (a `main` pode avançar com o merge do #812 pelo SWE entre ciclos).

---

# STATE — sessão 2026-12-11T (ciclo 214 — axe nas rotas de senha, spec 196)

**Atualizado:** 2026-12-11T18:30-04:00 · **session_title:** `flora - axe nas rotas de senha (ciclo 214)` · **session_id:** `orch-20261211T1830-214-password-axe` · **Alvo:** worktree `214-password-axe` (base `github/dev@a6b9eb620`, spec 196)

## Bloco 5 — decisão (antes do Bloco 6)

- **Critério:** `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador **3125**.
- **Candidato:** `AXE-214a` (GOVERNANÇA por falso-negativo demonstrável) — spec e2e novo levando `/change-password` e a seção Senha ao gate de axe WCAG 2.2 AA existente (o seed-flow audita settings, mas com `authMethod` ausente a seção nunca aparece; a forçada nunca é visitada). Pontuação: 3 × 4 × 2 × 3 × 5 = **360/3125**. Teto GOV ok (último GOV nos ciclos 206/207).
- **Consumidor nomeado:** o gate de a11y do projeto (padrão zero-achados do seed-flow) e os usuários das rotas de senha.
- **Comando de prova:** `bun run test:e2e -- password-routes-a11y` local **3 passed** com as duas anotações `wcag-axe` limpas; unit 153/32 reexecutados.
- **DoD:** spec 196 com assess `go`; zero violações nas duas superfícies; tríade no PR.
- **Abertura:** zero PRs abertos; #809 MERGED pelo SWE entre ciclos (2026-12-11T18:28:23Z, `main=a981a3160`); prod `ok=true` 7/7 [EV] na 1ª sonda; INBOX sem delta; preservadas intocadas. Reconciliação cabe ao §7 pós-merge.

---

# STATE — sessão 2026-12-11S (ciclo 213 — 401 de sessão expirada no form de senha, spec 195)

**Atualizado:** 2026-12-11T17:45-04:00 · **session_title:** `flora - 401 de sessão expirada no form de senha (ciclo 213)` · **session_id:** `orch-20261211T1745-213-session-expired-ux` · **Alvo:** worktree `213-session-expired-ux` (base `github/dev@e42ff6052`, spec 195)

## Bloco 5 — decisão (antes do Bloco 6)

- **Critério:** `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador **3125**.
- **Candidato:** `EXPIRED-213a` (CORREÇÃO, fluxo de bug com preserved declarado) — discriminar no `PasswordChangeForm` o 401 do extractor (sessão inválida, texto puro) do 401 do handler (`invalid_credentials`): sessão ⇒ logout local + `/login?error=session_expired` com mensagem própria. Pontuação: 3 × 4 × 2 × 4 × 4 = **384/3125**. Derrotado: axe dedicado às rotas de senha (288).
- **Consumidor nomeado:** usuário com sessão expirada/revogada no meio do form (inclusive revogada pela troca em outra sessão — spec 193).
- **Comando de prova:** suítes frontend verdes server 153/153 + client **32/32** (regressão da credencial intacta + 3 casos novos); oráculo PASS (161).
- **DoD:** spec 195 com assess `go`; dois formatos de 401 lidos no código; tríade no PR.
- **Abertura:** zero PRs abertos; #806 MERGED pelo SWE entre ciclos (2026-12-11T17:43:44Z, `main=93b33f926`); prod `ok=true` 7/7 [EV] em retry (timeout web transitório na 1ª sonda); INBOX sem delta; preservadas intocadas. Reconciliação cabe ao §7 pós-merge.

---

# STATE — sessão 2026-12-11R (ciclo 212 — troca voluntária de senha em settings, spec 194)

**Atualizado:** 2026-12-11T16:53-04:00 · **session_title:** `flora - troca voluntária de senha em settings (ciclo 212)` · **session_id:** `orch-20261211T1653-212-settings-password` · **Alvo:** worktree `212-settings-password` (base `github/dev@b5447a612`, spec 194)

## Bloco 5 — decisão (antes do Bloco 6)

- **Critério:** `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador **3125**.
- **Candidato:** `SETTINGS-212a` (IMPLEMENTAÇÃO) — fecha o follow-up de troca voluntária (specs 191/192): seção "Senha" em settings para sessões por senha, reusando o form da 192 extraído como `PasswordChangeForm`; `AuthState` persiste o método de login. Pontuação: 3 × 4 × 2 × 3 × 4 = **288/3125** (derrotado por dependência nos ciclos 210/211; agora destravado pelas specs 192+193).
- **Consumidor nomeado:** qualquer usuário com senha local que queira rotacionar por iniciativa própria.
- **Comando de prova:** suítes frontend verdes + captura real `CAPTURE PASS` (login sinalizado → forçada → org → settings → voluntária → confirmação); server 153/153, client 29/29.
- **DoD:** spec 194 com assess `go`; extração sem regressão na página forçada; seção só p/ método `password`; tríade no PR.
- **Abertura:** zero PRs abertos; #803 MERGED pelo SWE entre ciclos (2026-12-11T16:52:49Z, `main=4d138068f`); prod `ok=true` 7/7 [EV] na 1ª sonda; INBOX sem delta; preservadas intocadas. Reconciliação cabe ao §7 pós-merge.

---

# STATE — sessão 2026-12-11Q (ciclo 211 — revogação de sessões na troca de senha, spec 193)

**Atualizado:** 2026-12-11T15:55-04:00 · **session_title:** `flora - revogação de sessões na troca de senha (ciclo 211)` · **session_id:** `orch-20261211T1555-211-session-revocation` · **Alvo:** worktree `211-session-revocation` (base `github/dev@d464b18b2`, spec 193)

## Bloco 5 — decisão (antes do Bloco 6)

- **Critério:** `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador **3125**.
- **Candidato:** `REVOK-211a` (IMPLEMENTAÇÃO) — fecha a limitação v1 da spec 191 e o advisory verify→replace da ACR #795: revogar as demais sessões antes de rotacionar + CAS no `replace_password_hash`. Pontuação: 3 × 4 × 2 × 4 × 4 = **384/3125** (placar do ciclo 210). Derrotado: troca voluntária em settings (288).
- **Consumidor nomeado:** usuários que rotacionam a credencial (sessões pré-troca — inclusive as do admin provisionador — morrem na troca).
- **Comando de prova:** leg `auth` **31/31** em PG18 fresco (contrato novo: alheia 401 no refresh, atual 200, 1 ativa; CAS direto); workspace test exit 0; clippy/fmt/oráculo PASS (**161** total).
- **DoD:** spec 193 com assess `go`; contrato cobrindo revogação+CAS; piso lockstep; tríade no PR.
- **Abertura:** zero PRs abertos; #800 MERGED pelo SWE entre ciclos (2026-12-11T15:54:52Z, `main=0192fbae4`); prod `ok=true` 7/7 [EV] em retry (timeout web transitório na 1ª sonda); INBOX sem delta desde o 210; preservadas intocadas. Reconciliação cabe ao §7 pós-merge.

---

# STATE — sessão 2026-12-11P (ciclo 210 — UI de troca forçada de senha, spec 192)

**Atualizado:** 2026-12-11T14:44-04:00 · **session_title:** `flora - troca forçada de senha no frontend (ciclo 210)` · **session_id:** `orch-20261211T1444-210-forced-password-ui` · **Alvo:** worktree `210-forced-password-ui` (base `github/dev@7b13fa0a4`, spec 192)

## Bloco 5 — decisão (antes do Bloco 6)

- **Critério:** `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador **3125**.
- **Candidato:** `UI-210a` (IMPLEMENTAÇÃO) — fecha o follow-up nomeado da spec 191/#795: UI de troca forçada no browser consumindo o flag `must_change_password` (página `/change-password`, guard no `(app)`, flag persistido no `AuthState`). Pontuação: 4 × 4 × 3 × 3 × 4 = **576/3125**. Derrotado: revogação de sessões pós-rotação (3 × 4 × 2 × 4 × 4 = 384 — só importa depois que a UI faz rotacionar).
- **Consumidor nomeado:** usuários locais provisionados por admins no navegador (sem UI, o controle da spec 191 era inerte no browser).
- **Comando de prova:** suítes frontend verdes + captura real headless `CAPTURE PASS` (bootstrap → provisiona → login → troca → `/select-org`); server 153/153, client 24/24.
- **DoD:** spec 192 com assess `go`; testes client no job required; captura real registrada; tríade no PR. Troca voluntária em settings e revogação de sessões = follow-ups registrados.
- **Abertura:** zero PRs abertos; #797 MERGED pelo SWE entre ciclos (2026-12-11T14:23:52Z, `main=eed74650a`, tree `d1788726e` == dev); prod sondada `ok=true` 7/7 [EV] (smoke pós-#797, retry após timeout transitório); staging API em `[NV]` (host presumido não resolve); `visual/154-157` (1 commit de PNGs, sem worktree) preservada desconhecida; `impl/*` preservados intocados. Reconciliação cabe ao §7 pós-merge.

---

# STATE — sessão 2026-12-11O (ciclo 209 — delta de INBOX + must_change_password spec 191)

**Atualizado:** 2026-12-11T13:15-04:00 · **session_title:** `flora - triagem delta INBOX + must_change_password (ciclo 209)` · **session_id:** `orch-20261211T1315-209-inbox-delta-mustchange` · **Alvo:** worktree `209-must-change-password` (base `github/dev@065b53f20`, spec 191)

## Bloco 5 — decisão (antes do Bloco 6)

- **Critério:** `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador **3125**.
- **Candidato:** `MUSTCHANGE-209a` (IMPLEMENTAÇÃO) — fecha o DEFER-1 do INBOX lights-out (qualificação 137): flag `must_change_password` backend v1 (migration + provisionamento por admin + sinal no login + `POST /auth/change-password`). Pontuação: 3 × 4 × 3 × 2 × 4 = **288/3125**. O delta de INBOX (item soberania/cloudflare) é Tier 4 de outro dono — processado por verificação + recibo no INBOX do repo dono, sem execução.
- **Consumidor nomeado:** usuários locais provisionados por admins + admins que provisionam (credencial inicial deixa de ser permanente).
- **Comando de prova:** leg `auth` **30/30** em PG18 fresco (contrato novo do ciclo completo); rbac 7/7; clippy/fmt/oráculo PASS (**160** total).
- **DoD:** spec 191 com assess `go`; contrato cobrindo sinal→401→422→troca→limpo; piso lockstep; tríade no PR. UI de troca forçada = follow-up registrado.
- **Abertura:** #793 MERGED pelo SWE entre os ciclos (#793 mergeado pelo SWE em 2026-12-11T13:09:40Z; `main` atual `d9865faeb`); zero PRs abertos ao abrir; tags=0. Reconciliação cabe ao §7 pós-merge se aplicável.

---

# STATE — sessão 2026-12-11N (ciclo 208 — triagem dos INBOX abertos)

**Atualizado:** 2026-12-11T12:40-04:00 · **session_title:** `flora - triagem dos INBOX abertos (ciclo 208)` · **session_id:** `orch-20261211T1240-208-inbox-triage` · **Alvo:** worktree `208-inbox-triage` (base `github/dev@b71a1006f`)

## Bloco 5 — decisão (antes do Bloco 6)

- **Critério:** `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador **3125**.
- **Candidato:** `TRIAGE-208a` (CORREÇÃO por evidência) — processar sob autorização do operador os 3 INBOX do Flora + 13 `INBOX-flora-*` da Autonoma: classificar cada necessidade como resolvida (com prova), delegada ao INBOX do agente dono (Autonoma/SWE) ou candidata local futura; e corrigir o que a reexecução do `legacy-scan` pinado achou. Pontuação: 3 × 5 × 4 × 3 × 4 = **720/3125** (carga: 108; streaming: 54; import: 48).
- **Consumidor nomeado:** Autonoma/SWE (delegação consolidada com next_action por item) + operadores futuros do Flora (disposições anexadas aos INBOX locais).
- **Comando de prova:** endpoints prod+staging `ok=true` [EV]; legacy-scan 1→**0 findings** pós-fix; suítes frontend verdes (server 153, client 15).
- **DoD:** disposições append-only nos INBOX locais + arquivo de delegação na Autonoma + fix de sincronização do meta `color-scheme`; tríade no PR. Itens Tier 4 apenas reencaminhados com estado verificado — nenhum executado por agente.
- **Abertura:** #790 MERGED pelo SWE (`main=05b8a18f9`); #793 OPEN aguardando SWE (required verdes no ciclo 207) — drenado como fila intocada; tags=0.

---

# STATE — sessão 2026-12-11M (ciclo 207 — cache de browsers do Playwright no CI)

**Atualizado:** 2026-12-11T11:50-04:00 · **session_title:** `flora - cache de browsers do Playwright no CI (ciclo 207)` · **session_id:** `orch-20261211T1150-207-browser-cache` · **Alvo:** worktree `207-browser-cache` (base `github/dev@00655398d`)

## Bloco 5 — decisão (antes do Bloco 6)

- **Critério:** `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador **3125**.
- **Candidato:** `CACHE-207a` (GOVERNANÇA-otimização) — `actions/cache` de `~/.cache/ms-playwright` com chave idêntica (lockfiles) nos dois jobs que instalam Chromium. Pontuação: 2 × 4 × 2 × 4 × 3 = **192/3125**. Derrotados: carga sob caps (108, fidelidade de venue), streaming do export (54, sem demanda provada), import JSON (48, esforço/risco altos). Exceção declarada ao teto de governança: segundo GOV consecutivo (206 foi elevação por falso-verde demonstrável; este executa advisory registrada daquela ACR, com efeito mensurável em CI — não é ciclo-nota).
- **Consumidor nomeado:** todas as runs futuras dos jobs `frontend-build` (required, todo PR/push) e `e2e-browser` — tempo de download do browser eliminado em cache hit.
- **Comando de prova:** guards locais PASS com o diff; prova remota = CI do PR (save) + run seguinte com hit no log.
- **DoD:** diff mínimo (+19 linhas, 2 workflows); nenhum contexto/piso tocado; tríade no PR.
- **Abertura:** #783 MERGED pelo SWE (`main=bef79aa5f`); zero PRs abertos; tags=0. Reconciliação cabe ao §7 pós-merge.

---

# STATE — sessão 2026-12-11L (ciclo 206 — suíte client promovida ao gate required)

**Atualizado:** 2026-12-11T11:10-04:00 · **session_title:** `flora - promover suite client ao gate required (ciclo 206)` · **session_id:** `orch-20261211T1110-206-client-required-gate` · **Alvo:** worktree `206-client-required-gate` (base `github/dev@c2484b8ec`)

## Bloco 5 — decisão (antes do Bloco 6)

- **Critério:** `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador **3125**.
- **Candidato:** `GATE-206a` (GOVERNANÇA — falso-verde demonstrável, elegível pelo Anexo F) — executar o projeto Vitest `client` dentro do job required existente `frontend-build` (steps novos de install Chromium + test), sem trocar nome de contexto/proteção. Pontuação: 4 × 4 × 3 × 3 × 3 = **432/3125**. Derrotados: carga 2vCPU sob caps (108, fidelidade de venue baixa), import JSON (48, esforço/risco altos), streaming do export (54, sem demanda provada).
- **Consumidor nomeado:** o próprio gate required `frontend-build` (e todo PR futuro) — fecha a superfície de falso-verde que deixou a suíte client apodrecer 9 testes sem sinal.
- **Comando de prova:** suíte client local **15/15**; path-policy/canaries/oráculo/deploy PASS com o diff; prova definitiva = `frontend-build` verde no CI do PR com os steps novos.
- **DoD:** diff mínimo só em `ci.yml` (+7 linhas); nenhum contexto renomeado; gate-proof segue último step; tríade no PR.
- **Abertura:** #783 MERGED pelo SWE (`main=bef79aa5f`); comentário de escalação do ciclo 205 repostado com sucesso após 504 transitório do GitHub; tags=0. Teto de governança: exceção justificada (único GOV desde o ciclo 200, com falso-verde demonstrado).

---

# STATE — sessão 2026-12-11K (ciclo 205 — correção da suíte client de login)

**Atualizado:** 2026-12-11T10:30-04:00 · **session_title:** `flora - correcao da suite client de login (ciclo 205)` · **session_id:** `orch-20261211T1030-205-login-client-fixes` · **Alvo:** worktree `205-login-client-fixes` (base `github/dev@2a913e525`)

## Bloco 5 — decisão (antes do Bloco 6)

- **Critério:** `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador **3125**.
- **Candidato:** `CLIENT-205a` (CORREÇÃO) — projeto Vitest `client` estava vermelho sem nenhum gate required executá-lo (sonda local: 9/15 falhando no `login-error.svelte.spec.ts`). Pontuação: 3 × 5 × 3 × 3 × 4 = **540/3125** (carga 2vCPU: 108, venue infiel; import JSON: 48, esforço/risco altos).
- **Consumidor nomeado:** desenvolvedores/agentes que confiam na suíte de componentes em browser real — hoje ela mente por abandono silencioso.
- **Comando de prova:** `bun run test:unit -- --run --project client` → **15/15 passed**; check 0/0; lint limpo; server 153/153.
- **DoD:** suíte client verde por execução + bloco morto do botão firstSetup removido (ramo inalcançável pós-redesenho) + chaves i18n órfãs removidas; promoção do projeto a required fica recomendação registrada ao SWE (fora do escopo).
- **Abertura:** #783 MERGED pelo SWE (`main=bef79aa5f`, 2026-12-11T10:09:57Z); zero PRs abertos; tags=0. Reconciliação cabe ao §7 pós-merge se aplicável.

---

# STATE — sessão 2026-12-11J (ciclo 204 — botão Exportar workspace na UI)

**Atualizado:** 2026-12-11T02:30-04:00 · **session_title:** `flora - botao de exportar workspace na UI (ciclo 204)` · **session_id:** `orch-20261211T0230-204-workspace-export-ui` · **Alvo:** worktree `204-workspace-export-ui` (base `github/dev@c5d2000dd`)

## Bloco 5 — decisão (antes do Bloco 6)

- **Critério:** `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador **3125**.
- **Candidato:** `UI-204a` (IMPLEMENTAÇÃO) — botão "Exportar workspace" na página de tarefas consumindo o endpoint da spec 190 (entregue no ciclo 203), espelhando `exportTasks()`. Pontuação: 3 × 4 × 2 × 3 × 4 = **288/3125** (carga 2vCPU: 108, fidelidade de venue baixa; import JSON: 48, escopo/integridade maiores).
- **Consumidor nomeado:** usuários da UI web (membros exportam o workspace pela página de tarefas, sem API manual).
- **Comando de prova:** e2e Playwright headless `workspace-export.e2e.ts` **PASS** (download real + JSON conferido + captura salva); `bun run check/lint/test:unit(server)/build` verdes.
- **DoD:** botão funcional com download real provado por e2e; i18n pt-BR; nenhum backend/gate alterado; tríade no PR.
- **Abertura:** #783 `dev→main` OPEN aguardando SWE (required verdes no ciclo 203) — fila do SWE intocada; tags=0. Reconciliação cabe ao §7 pós-merge.

---

# STATE — sessão 2026-12-11I (ciclo 203 — export de workspace spec 190)

**Atualizado:** 2026-12-11T01:15-04:00 · **session_title:** `flora - exportacao de workspace P1 (ciclo 203)` · **session_id:** `orch-20261211T0115-203-workspace-export` · **Alvo:** worktree `203-workspace-export` (base `github/dev@042f30e64`, spec 190 via create-new-feature)

## Bloco 5 — decisão (antes do Bloco 6)

- **Critério:** `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador **3125**; IMPLEMENTAÇÃO (break da sequência GOV/CORREÇÃO dos ciclos 200/201/202 no teto de governança).
- **Candidato:** `EXPORT-203a` (IMPLEMENTAÇÃO, P1 do OBJETIVO) — `GET /workspaces/{id}/export` JSON completo, membership-gated pelo precedente do export de tarefas. Pontuação: 4 × 4 × 2 × 2 × 3 = **192/3125** (carga 2vCPU: 108 com fidelidade de venue baixa; OTLP: 24, desenho/receiver pendentes).
- **Consumidor nomeado:** admins/membros da org via API (scripts), fora dos artefatos do ciclo.
- **Comando de prova:** leg `workspace` **5/5** em PG18 fresco (2 contratos novos); fmt/clippy PASS; oráculo PASS (**159** total, workspace 3→5 lockstep).
- **DoD:** endpoint + contratos (membro completo; não-membro 403; cross-org 422) + piso lockstep + tríade no PR; UI/streaming como follow-ups registrados fora da v1.
- **Abertura:** #780 MERGED pelo SWE (`main=c02b76645`); zero PRs abertos; tags=0. Reconciliação `main→dev` caberá ao §7 pós-merge.

---

# STATE — sessão 2026-12-10H (ciclo 202 — auditoria holdout WS8 + fixes)

**Atualizado:** 2026-12-10T23:35-04:00 · **session_title:** `flora - drenagem do holdout IAM/multi-tenancy (ciclo 202)` · **session_id:** `orch-20261210T2335-202-holdout-drain` · **Alvo:** worktree `202-holdout-drain` (base `github/dev@bb6aa8424`)

## Bloco 5 — decisão (antes do Bloco 6)

- **Critério:** `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador **3125**; herança precede feature nova (§F).
- **Candidato:** `HOLDOUT-202a` (CORREÇÃO) — drenar/valida a suíte holdout preservada (`impl/flora-holdout`, triage 189): auditoria provou conteúdo já mergeado via #747 (diff zero exceto `support.rs` +1 linha e mock evoluído); o incremento real vira a **execução** da suíte no head atual, que achou 5 falhas reais. Pontuação original estimada 108/3125 (3×3×2×2×3) — a auditoria elevou confiança/fechamento ao virar correção com regressão contratual.
- **Consumidor nomeado:** verificação independente de release (holdout derivada dos contratos do portfólio, não da implementação).
- **Comando de prova:** suíte holdout PG18 **9/9** + plain **6/6**; leg auth **29/29**; gate oráculo PASS (**157** total após bump 28→29).
- **DoD:** 2 fixes de código (refresh recheca membership → 401; verifier exige header alg == JWK alg declarado), regressão contratual com piso lockstep, adaptações de teste ao contrato entregue (166), branch preservada intacta com razão atualizada no ledger; tríade no PR.
- **Abertura:** #777 MERGED pelo SWE (main `79910bb15`), zero PRs abertos, tags=0; reconciliação `main→dev` caberá ao §7 pós-merge deste ciclo.

---

# STATE — sessão 2026-12-10G (ciclo 201 — round-trip HITL D15 Flora→Autonoma)

**Atualizado:** 2026-12-10T22:20-04:00 · **session_title:** `flora - proximo incremento 80/20 (ciclo 201)` · **session_id:** `orch-20261210T2220-201-hitl-roundtrip` · **Alvo:** worktree `201-hitl-roundtrip` (base `github/dev@7eccd6a86`)

## Bloco 5 — decisão (antes do Bloco 6)

- **Critério:** `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador **3125**; teto de governança respeitado (ciclo 200 foi GOVERNANÇA/docs — este é CORREÇÃO com consumidor executável).
- **Candidato:** `D15-201a` (CORREÇÃO) — executar a verificação round-trip do contrato HITL (RT-001…009) contra os validadores atuais da Autonoma, nunca executada desde o plano de 2026-11-21. Pontuação: impacto 4 × confiança 4 × fechamento 4 × esforço⁻¹ 3 × risco⁻¹ 4 = **768/3125**. Derrotados: drenagem do holdout preservado (54/3125, rebase pesado — ciclo próprio), import/export P1 (96/3125, feature nova em ciclo único).
- **Consumidor nomeado:** `ingest_flora_hitl_receipt` da MDMV-Autonoma — executa de fato no harness (import somente-leitura), fora dos artefatos do ciclo.
- **Comando de prova:** `python3 scripts/contract/check_hitl_receipt_roundtrip.py` → **16/16 PASS** (2026-12-10; contagem inicial 11/11 da rodada 1 da ACR, sincronizada na rodada 2); `--self-test` PASS; `cargo test -p flora-api hitl_receipt` 3 passed; gate PASS 15/156.
- **DoD:** harness no repo + bug D15 atualizado (proposta→aplicada/verificada) + divergência RT-004b registrada nos dois lados (bug test.md + INBOX `INBOX-flora-hitl-rt004b-next-stage-case-2026-12-10.md` na Autonoma); nenhum código Flora alterado (sem drift encontrado); tríade no PR antes do merge em `dev`.
- **Abertura:** PR #772 `dev→main` MERGED pelo SWE entre os ciclos (`github/main@8386f02b4`); zero PRs abertos na abertura; probes de produção `ok=true` pós-merge; `main` não-ancestral de `dev` (reconciliação cabe ao próximo ciclo de promoção, §7).

---

# STATE — sessão 2026-12-10F (ciclo 200 — fechamento operacional Seed: drift README/AGENTS)

**Atualizado:** 2026-12-10T21:45-04:00 · **session_title:** `flora - fechamento operacional Seed v0.1 (ciclo 200)` · **session_id:** `orch-20261210T2145-seed200-readme-drift` · **Alvo:** worktree `200-readme-drift` (base `github/dev@492bed37e`)

## Bloco 5 — decisão (antes do Bloco 6)

- **Critério:** `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador **3125**. Exceção de governança justificada: corrige falso-verde documental demonstrável (contagens hardcoded erradas pela 2ª vez).
- **Candidato:** `DOC-200a` (GOVERNANÇA) — README sem números hardcoded de legs/contratos (fonte = oráculo `check_gate_integrity.py`) + adoção da `AGENTS.md` verificada herdada da sessão anterior. Pontuação: impacto 2 × confiança 5 × fechamento 3 × esforço⁻¹ 5 × risco⁻¹ 5 = **750/3125**.
- **Consumidor nomeado:** leitores do README/AGENTS (SWE, operadores, agentes futuros) — contagem errada vira decisão errada de gate/release.
- **Comando de prova:** `check_gate_integrity.py` PASS (15/156) na worktree; paths do AGENTS 36/36; `check_endpoints.py` ok=true (7×200) em 2026-12-10.
- **DoD:** diff só docs/artefatos; tríade no PR (CI head exato + roteiro + ACR); merge em `dev` só com tríade; Tier 4 (tag `v0.39.0`, ADR-0006 passo 2, envs bootstrap, IdP real, carga 2vCPU/4GB) escalado no pacote do PR #772 — nunca executado pelo agente.
- **Drenagem na abertura:** #772 `dev→main` GREEN (required) ⇒ fila do SWE, intocado; `impl/flora-{rp-hardening,tenant-rls,holdout}` preservadas (conteúdo já mergeado via 191/195/190); `origin/dev` Forgejo defasado (`57d8c6644`), base = `github/dev`.

---

# STATE — sessão 2026-12-10E (ciclo 199 — endurance dos canários CI)

**Atualizado:** 2026-12-10T16:40-04:00 · **session_title:** `Flora - 199 endurance canarios CI` · **session_id:** `orch-20261210T2035Z-199-ci-canary-hardening` · **Alvo:** worktree `199-ci-canary`

## Bloco 5 — decisão (antes do Bloco 6)

- **Critério:** `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador **3125**.
- **Candidato:** `CI-199a` (CORREÇÃO) — fechar os falsos-negativos F1 mutation-provados pelo ACR de #768 no `check_ci_canaries.py` (needs multilinha, coe por expressão/caixa/comentário, save-if alargado, `paths:` de workflow, schedule só em comentário, `if:` de step, advisory sem `needs`), com `--self-test` de mutações.
- **Pontuação:** impacto 3 × confiança 5 × fechamento 3 × esforço⁻¹ 4 × risco⁻¹ 4 = **720/3125**.
- **Consumidor nomeado:** mantenedores de CI/autores de PR — um canário que passa com encoding fora do idioma vira gate vazio silencioso.
- **Comando de prova:** `python3 scripts/ci/check_ci_canaries.py` e `--self-test`; path-policy/gate-integrity/deploy PASS; pisos inalterados 15/156.
- **DoD:** cada mutação F1 detectada pelo self-test; árvore real PASS; nenhuma mudança de contexto/proteção/workflow semântico; PR com tríade.

---

# STATE — sessão 2026-12-10D (ciclo 198 — CI repaginação Fase A)

**Atualizado:** 2026-12-10T16:05-04:00 · **session_title:** `Flora - 198 CI repaginacao fase A` · **session_id:** `orch-20261210T1605-04-198-ci-fase-a` · **Alvo:** worktree `198-ci-fase-a`

## Bloco 5 — decisão (antes do Bloco 6)

- **Critério:** `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador **3125**.
- **Candidato:** `CI-198a` — Fase A da repaginação (INBOX 2026-12-08, decisão SWE A): baseline versionada, canários estáticos (`check_ci_canaries.py`), namespaces de cache Rust por job (save só em `main`) e DEFER registrado do agregador único `if: always()` (Tier-4: exige janela do SWE + canários verdes).
- **Pontuação:** impacto 4 × confiança 4 × fechamento 3 × esforço⁻¹ 4 × risco⁻¹ 4 = **768/3125**.
- **Consumidor nomeado:** mantenedores de CI e autores de PR (baseline reproduzível + guarda contra gate vazio/path-gating indevido).
- **Comando de prova:** `python3 scripts/ci/check_ci_canaries.py`; `python3 scripts/ci/measure_ci_baseline.py --limit 50`; `check_gate_integrity.py` + `check_deploy_workflows.py` + `check_ci_path_policy.py` PASS.
- **DoD:** canários verdes local e no CI (step em `rust-build`), baseline snapshot versionada, caches nomeados por job sem salvar fora de `main`, DEFER do agregador com gatilho registrado; nenhuma mudança de contexto required/proteção/secrets/deploy.

---

# STATE — sessão 2026-12-10C (ciclo 197 — BF-06: expiração do wildcard em código)

**Atualizado:** 2026-12-10T15:45-04:00 · **session_title:** `Flora - 197 BF-06 expiracao do wildcard` · **session_id:** `orch-20261210T1524-04-197-bf06-wildcard-expiry` · **Alvo:** worktree `197-bf06`

## Bloco 5 — decisão (antes do Bloco 6)

- **Critério:** `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador **3125**.
- **Candidato:** `BF-06` — executar o ADR-0007 em código: rejeitar `*` após 2026-11-29 na validação de config e no login wildcard; recuperação por e-mail exato preservada.
- **Pontuação:** impacto 4 × confiança 5 × fechamento 4 × esforço⁻¹ 4 × risco⁻¹ 4 = **1280/3125**.
- **Consumidor nomeado:** operador de deploy (startup falha fechado se a env expirada persistir) e qualquer cliente de login por senha (selector expirado nunca resolve admin).
- **Comando de prova:** `cargo test -p flora-core --lib bootstrap`; contratos DB auth/bootstrap em PG18 fresco; `check_gate_integrity.py` (pisos inalterados 15/156).
- **DoD:** `*` rejeitado após a data em validate + `wildcard_active()` no login; testes unitários com data injetada e contratos atualizados; AGENTS/ROADMAP/ADR-0007 anotados; PR com tríade. Remoção operacional das envs segue com o SWE (B+A).

---

# STATE — sessão 2026-12-10B (ciclo 194 — métrica de rate limit degradado)

**Atualizado:** 2026-12-10T12:40Z · **session_title:** `Flora - 194 metrica de rate limit degradado` · **session_id:** `orch-20261210T1240Z-194-ratelimit-metric` · **Alvo:** `/home/luis/development/MDMV/projetos/flora`

## Bloco 5 — decisão (antes do Bloco 6)

- **Critério:** `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador **3125**.
- **Candidato:** `RL-METRIC-01` — expor `flora_ratelimit_valkey_fallbacks_total` em `/metrics`, incrementado uma vez por evento de erro/timeout do Valkey no rate limiter (quando o cooldown de 5 s é armado e o caminho cai para a janela em memória). Fecha o advisory "métrica de modo degradado" registrado no release do ciclo 193.
- **Pontuação:** impacto 4 × confiança 5 × fechamento 3 × esforço⁻¹ 4 × risco⁻¹ 4 = **960/3125**.
- **Consumidor nomeado:** operador de deploy com Prometheus (Seed/Sprout/Grove) que precisa detectar que a proteção por IP degradou para memória por nó; comportamento observável: contador monotônico com HELP/TYPE no scrape, incrementado apenas em falha/timeout do Valkey configurado.
- **Comando de prova:** `cargo test -p flora-api metrics` e `cargo test -p flora-api rate_limit`; `python3 scripts/ci/check_gate_integrity.py` (pisos inalterados: 14 legs / 145); `cargo clippy --workspace --all-targets -- -D warnings`.
- **DoD:** métrica exposta e testada (render + bookkeeping de falha), sem mudar limites/janelas/config/migrações; ADR-0009 anotado; PR em `dev` com tríade (CI verde no head exato, evidência, ACR).
- **Ineligíveis neste ciclo:** `BF-05` (autorização SE), `BF-06`/`REL-01` (decisão humana), `EVALSHA`/wiring test (advisory sem consumidor provado neste ciclo).

---

# STATE — sessão 2026-12-10 (ciclo 193 — RATE-01: topologia/wiring do rate limit)

**Atualizado:** 2026-12-10T09:40Z · **session_title:** `Flora - 193 rate-limit topologia e wiring` · **session_id:** `orch-20261210T0930Z-193-rate-limit` · **Alvo:** `/home/luis/development/MDMV/projetos/flora`

## Bloco 5 — decisão (antes do Bloco 6)

- **Critério:** `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador **3125**.
- **Candidato:** `RATE-01` — wire do Valkey já existente no `RateLimiterState`, `EVAL` atômico (sem TTL órfão) e cap de memória do fallback. Fecha o item "rate-limit topology/wiring definido" do fechamento Seed v0.1 sem novo config nem infra obrigatória.
- **Pontuação:** impacto 4 × confiança 5 × fechamento 4 × esforço⁻¹ 3 × risco⁻¹ 3 = **720/3125**.
- **Consumidor nomeado:** operador de deploy multi-nó (Sprout/Grove com Valkey) e qualquer cliente de endpoints públicos sob ataque de credenciais; comportamento observável: contadores compartilhados e 429 consistente entre réplicas; nenhum bloqueio permanente por TTL ausente.
- **Comando de prova:** `VALKEY_URL=… cargo test -p flora-tests 'contract::ratelimit::db_' -- --ignored --test-threads=1`; `python3 scripts/ci/check_gate_integrity.py`.
- **DoD:** `RATE-01` fechado (implementação + ADR-0009 + leg CI), PR em `dev` com tríade. RLS/`BF-05`, `BF-06`, `REL-01` seguem decisão humana/SWE.

# STATE — sessão 2026-12-08 (ciclo 181 — Tier 4, fatia 1: prova de gate)

**Atualizado:** 2026-12-08T18:05Z · **session_title:** `flora - Tier 4: prova de gate do mesmo SHA no deploy` · **session_id:** `20261208T1800-flora-tier4-181` · **Alvo:** `/home/luis/development/MDMV/projetos/flora`

## Bloco 5 — decisão (antes do Bloco 6)

- **Critério:** `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador **3125**.
- **Candidato:** `T4-181a` — cada required job publica um status `gate-proof/<tree>/<job>` somente após sucesso no mesmo SHA; os quatro deploy workflows falham fechado antes de login/build/webhook quando a prova não existe ou diverge. Mantém gatilhos, required contexts e proteção intactos nesta fatia.
- **Pontuação:** impacto 5 × confiança 5 × fechamento 4 × esforço⁻¹ 3 × risco⁻¹ 3 = **900/3125**. Fecha o item `CI-04a` (deploy sem prova de gate) e muda a prioridade do restante.
- **Consumidor nomeado:** operador de deploy e autores de PR que dependem de deploy correto por SHA.
- **Comportamento observável:** com SHA/tree divergentes ou prova ausente, o job de deploy falha antes de publicar imagem/chamar webhook; com prova válida, continua.
- **Comando de prova:** `python3 scripts/ci/check_deploy_workflows.py` e `--self-test`; mutações em cópia temporária (prova removida, prova depois do login, SHA trocado, tree divergente) devem falhar com exit 1.
- **DoD:** `CI-04a` fechado; PR mesclado em `dev` com required GREEN, roteiro e ACR; agregador `if: always()` e pools de cache ficam para fatias seguintes; nenhuma mudança de proteção nesta fatia.

---

# STATE — sessão 2026-12-08 (ciclo 179 — reconciliação)

**Atualizado:** 2026-12-08T16:22Z · **session_title:** `flora - reconciliação main-dev pós-693 e fechamento do ciclo 177` · **session_id:** `20261208T1500-flora-80-20-ciclo177` · **Alvo:** `/home/luis/development/MDMV/projetos/flora`

## Fechamento do ciclo 177 (repaginação CI B2)

- PR #689 mesclado em `dev` às **2026-12-08T16:16:51Z**, merge commit `f62841c4fa37fa652f907f6235b72bb47d50ef12`, head exato `6ac82e374d3b251ee72e68ec93fa6a4c2ff246ea`, com os quatro required contexts `completed/success` nesse SHA **[EV gh api]**. Roteiro/evidência: `.specify/validations/177-ci-repaginacao-b2/`; ACR em três rodadas (r1 `INCORRECT` com bloqueio HIGH corrigido, r2 `CORRECT`, incremental `CORRECT`); canários r2 #694/#695/#696 PASS.
- O SWE promoveu `dev → main` em `#693` (`main` @ `a523f7dc2`) enquanto o ciclo 177 fechava; por isso `main` não era ancestral de `dev`. Esta unidade 179 faz a reconciliação `main → dev` por merge, com árvore idêntica (`git diff --stat origin/dev..HEAD` vazio) **[EV]**.
- Não houve merge de `main` nem deploy por agente. PR #697 (`feature/178-task-assign`) pertence à sessão ativa `orch-20261208T-178-assign` (heartbeat 15:49:54Z) e permanece intacto **[EV ledger]**. Estado de produção e protection segue **[NV]**.

---

# STATE — sessão 2026-12-08 (ciclo 177)

**Atualizado:** 2026-12-08T15:10Z · **session_title:** `flora - ciclo 80/20: reconciliação 177 e repaginação CI B2` · **session_id:** `20261208T1500-flora-80-20-ciclo177` · **Alvo:** `/home/luis/development/MDMV/projetos/flora`

## Âncora e fechamento do ciclo 177 (reconciliação)

- PR #687 (`chore/177-reconcile-main`) mesclado em `dev` às **2026-12-08T15:05:08Z**, merge commit `dceaa4663de644d8bf80017f5db85fe777e746da`, head exato `4c8b9b0eb596ca22f58d11c0ddd159bcc5834edf` com `frontend-build`/`rust-build`/`db-tests`/`dependency-review` `completed/success` **[EV gh api]**.
- Após `git fetch --all`: `origin/dev dceaa4663`, `origin/main 25825d427`; `git merge-base --is-ancestor origin/main origin/dev` → exit 0; PRs abertos com base `dev` → zero **[EV]**. Topologia `dev → main` restaurada. Nenhum agente mesclou `main` nem executou deploy; estado de produção permanece **[NV]**.
- ACR independente: `CORRECT`, apenas achados low/advisory; publicada em https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/687#issuecomment-7521002331. Roteiro/evidência versionados em `.specify/validations/177-reconcile-main/`.

## Baseline de CI medido neste ciclo (INBOX 2026-12-08, item 1)

- 100 workflow runs de `pull_request` (50 SHAs, 24 PRs mapeados), janela 2026-12-06T22:55:02Z → 2026-12-08T15:04:35Z **[EV gh api]**.
- p50 duração do CI por PR: **8,75 min** (n=50) / **9,02 min** (n=24); runner-min por PR: média **18,57** (p50 19,50). p50 por job: `e2e-browser` 8,68 · `rust-build` 4,90 · `db-tests` 4,57 · `frontend-build` 0,80 min.
- `changes` apareceu em 6/50 execuções; não há agregador `if: always()`; não há baseline para o padrão novo **[EV]**. `pull_requests[]` vazio nos runs; mapeamento via `/commits/{sha}/pulls` **[EV]**.

## Bloco 5 — decisão 80/20 (registrada ANTES do Bloco 6)

- **Critério:** `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador **3125**.
- **Candidato escolhido:** `CI-177a` — tornar `changes` conservador: output `shared` versionado (lockfiles, `.github/workflows/**`, `scripts/ci/**`, toolchain/policy) e fallback “arquivo sem domínio ⇒ full” para os jobs advisory; manter os 4 required, proteção, secrets, deploy e cache intactos; acrescentar `schedule` nightly full.
- **Pontuação:** impacto 4 × confiança 5 × fechamento 4 × esforço⁻¹ 3 × risco⁻¹ 4 = **960/3125**. `fechamento=4`: fecha o item derivado `CI-01a` e muda a prioridade do restante de `CI-01`, cujas partes Tier 4 ficam com **DEFER documentado** (motivo: exigem operador; gatilho: autorização explícita do SWE).
- **Consumidor nomeado:** autores de PR e mantenedores de CI do Flora — comportamento observável: PR tocando arquivo `shared` executa os jobs advisory em vez de pulá-los; arquivo sem domínio também executa; execução noturna completa passa a existir.
- **Comando de prova:** `python3 scripts/ci/check_ci_path_policy.py` (novo, stdlib) + `python3 scripts/ci/check_gate_integrity.py` + `python3 scripts/ci/check_deploy_workflows.py --self-test` + parse YAML dos workflows.
- **DoD:** ao final, `CI-01a` passa a `fechado`; gates locais PASS; PR mesclado em `dev` com checks required GREEN no head exato, roteiro e ACR concluídos. Itens Tier 4 permanecem registrados como DEFER, não silenciosos.
- **Ineligíveis neste ciclo:** `BF-05`, `BF-06`, `REL-01`, `AUTHZ-01` (autorização/decisão humana), `MWG-01` (já entregue via #596 — ledger 354), `DOCS-01` (REFINAMENTO), `VER-01`/`OBS-01`/`RATE-01` (capacidade/não verificado).

---

# STATE — sessão 2026-11-17 (conflito add/add resolvido no merge PR #262)

> Ambos os registros foram preservados integralmente, em ordem cronológica.

## Registro do ciclo 047 (lado HEAD do PR #262)

# STATE — sessão 2026-11-17

**Atualizado:** 2026-11-17T13:54Z · **Alvo:** `/home/luis/development/MDMV/projetos/Arquivados/flora`

## Âncora e ciclo

- PR branch: `feature/047-release-manifest-lockstep-pr` @ `68f783c05` (3 commits cherry-picked de `github/dev@4ae58ccd2`).
- Branch original do ciclo: `feature/047-release-manifest-lockstep` @ `c68aeaf89` (mantida; não deletada).
- Ciclo 047 fechado: `go (scoped)` → spec/clarify/plan/checklist/tasks/analyze → implement → converge → validate (R4 aprovado) → release (R7).
- Decisão de governança BLOCO 0.a: **A (manter alvo)** — CI GitHub Actions, CLI `gh`, gate `scripts/ci/check_gate_integrity.py`. Factory `aa7600d8c809790dfc10861be540c98dffd2f09b` lida como fonte; nada materializado.
- Identidade 047 por inventário de artefatos (specs até 042; validations/releases até 046); `feature.json` gitignored pelo próprio `.specify/.gitignore`.

## Gates (todos executados nesta data)

- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo deny check bans licenses sources`, `cargo build --workspace`, `cargo test --workspace` (101 passed / 0 failed / 50 ignored): **exit 0**.
- `python3 scripts/ci/check_gate_integrity.py`: **PASS** (4 required checks, pisos 43).
- Frontend: `bun run check` (0/0), `bun run lint` (ok), `bun run test:unit -- --run --project server` (40/40), `bun run build`: **exit 0**.
- Asserção do workflow: `RED_EXIT=1` → `GREEN_EXIT=0` → `WORKFLOW_STEP_EXIT=0`.
- SDD nativo (substituição A): completeness PASS (38 specs), task-id uniqueness por arquivo PASS (440 tarefas), DAG PASS (0 arestas), converge append-only PASS (1 artefato).

## Comandos ausentes no alvo (não importados por decisão A)

`check_production_gate.py`, `hub_docs_gate.py`, `check_sdd_completeness.py`, `check_converge_append_only.py`, `check_task_id_uniqueness.py`, `check_work_order_dag.py` — todos exit 2 (arquivo inexistente). `python3 -m pytest -q` → exit 5 (nenhum teste Python no checkout). Substituídos pelos gates nativos acima.

## Remoto (verificado ao vivo via gh, 2026-11-17T13:53Z)

- PR **#262** — https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/262 — `OPEN`, `mergeStateStatus=BLOCKED`, 18 arquivos, +476/−2, 4 commits (o último registra este STATE.md).
- Checks: `pending` (db-tests, dependency-review, e2e-browser, frontend-build, rust-build, supply-chain-vet). Nenhum check obrigatório verde observado; sem aprovação, sem merge, sem auto-merge.

## Dívidas / próximo 80/20

1. Dívida de fase: validations/releases `043–046` sem `specs/` correspondentes; `plan.md` ausente em `025–042`; nenhum `analyze.md`/`converge.md` antes de 047.
2. Docs: prosa em `OBJETIVO.md`/`ROADMAP.md` defasada (001-033 vs 042); sem `docs/PROGRESSO.md`, `docs/research/index.md` (135 arquivos de research sem índice).
3. 30/33 releases sem SemVer e sem rollback explícito; 5/33 validations sem veredito textual.
4. `AGENTS.md` cita 7 crates e toolchain 1.98.0; código tem 5 membros + raiz e 1.98.1.
5. Defeitos em fila (ranqueamento do BLOCO 5): C3 `/api/v1/telemetry/logs` 404, C4 `/users/invite` 404, C5 RBAC stub + contrato vácuo, C6 RLS inerte (exige autorização SE).
6. `docs/architecture/` inexistente; nenhum HTML versionado para refresh. Arquivos `.archify/` são locais/gitignored.

## NV

Estado final dos checks remotos, branch protection, aprovadores, merges e releases: **[NV]** — reconsultar ao vivo antes de qualquer decisão de merge. Nenhuma alteração feita na factory.

---

## Registro do ciclo 048 (lado github/dev, PR #263)

# STATE — sessão 2026-11-17 (ciclo 048)

**Atualizado:** 2026-11-17T14:38Z · **Alvo:** `/home/luis/development/MDMV/projetos/Arquivados/flora`

## Âncora e ciclo

- Base: `github/dev@4ae58ccd2`; branch `feature/048-governance-drift`; NNN 048 resolvido por inventário (script auto-detectou 043, mas 043 já tem validation/release → `--number 048`).
- Decisão A preservada: CI GitHub Actions, CLI `gh`, gate `scripts/ci/check_gate_integrity.py`. Factory `214f6ce03be3c9882e03204b9a26dc7be2d53a7b` lida como fonte; nada materializado; 7 worktrees da factory ignorados.
- Ciclo 048 fechado: assess `go (scoped)` → spec/clarify/plan/checklist/tasks/analyze → implement → converge → validate R4 → release R7.
- PR #262 (ciclo 047) permanece em branch distinto; não foi tocado.

## Gates (executados)

- fmt/clippy/deny/build/test: exit 0; Rust 111 passed/0 failed/44 ignored.
- `check_gate_integrity.py`: PASS (4 required checks, pisos 43).
- Frontend: check 0/0, lint ok, 39/39 testes, build ok.
- SDD nativo: completeness PASS (38 specs), task-ID por arquivo PASS (440), DAG PASS, converge PASS (0 — vacuo nesta base).

## Ausentes no alvo (decisão A — não importados)

`check_production_gate.py`, `hub_docs_gate.py`, `check_sdd_completeness.py`, `check_converge_append_only.py`, `check_task_id_uniqueness.py`, `check_work_order_dag.py` → exit 2; `pytest -q` → exit 5. Substituídos pelos gates nativos acima.

## Dívidas / próximo 80/20

1. C3 `/api/v1/telemetry/logs` 404 (frontend `logger.ts:40,106`; sem rota) — próximo candidato (score 10.0).
2. C4 `/users/invite` 404 (`UserManager.svelte:18`) — 3.75.
3. C5 RBAC stub + contrato vácuo (decisão de dono pendente) — 2.08.
4. C6 RLS inerte — exige autorização SE.
5. Base `github/dev` não contém ciclos 044–046 do `dev` local; contagens divergem por isso.
6. `plan.md` ausente em 025–042; validations/releases 043–046 sem spec no `dev` local; `docs/PROGRESSO.md`, `docs/research/index.md` ausentes.

## SE decision request (registrado, não silenteado)

Constituição §VI exige "exatamente um arquivo por commit"; a prática observada no repo (inclusive commits anteriores) agrupa artefatos de um ciclo. Registrado como divergência de governança; não reinterpretado silenciosamente.

## NV

CI/PR/branch protection/aprovações/merges ao vivo: **[NV]** — reconsultar antes de qualquer decisão de merge. Nenhuma alteração na factory.

## Atualização — ciclo 049 (2026-11-17T15:39Z)

- Âncora: `github/dev@55363b3ca` (PR #263 **MERGED** por outra sessão); branch `feature/049-local-logger`; NNN 049 por inventário, nunca pelo nome do branch.
- Decisão A preservada. Nova regra de CLI condicional (`fj` p/ Forgejo, `gh` p/ GitHub) coincide com A: PRs neste repo vão para github.com via `gh`.
- Ciclo 049 fechado: C3 resolvido — `logger.ts` local-only (buffer 200 + `snapshot()`), contrato 002 reconciliado, teste `logger.spec.ts`. `analyze` encontrou e corrigiu conflito de SC na fonte; `lint` ficou RED e foi corrigido (`at(-1)`, `index`).
- Gates: Rust 111 passed/0 failed/44 ignored, frontend 41/41, `check_gate_integrity.py` PASS; todos exit 0.
- **Remoto verificado ao vivo:** PR #263 MERGED; PR #262 `DIRTY` (conflito) — não tocado. Demais estados **[NV]**.
- Próximo 80/20: C4 `/users/invite` 404 (3.75), C5 RBAC stub (2.08, decisão de dono), C6 RLS (0.80, autorização SE).
- Factory relida em `214f6ce03be3c9882e03204b9a26dc7be2d53a7b` (7 worktrees em voo); nada materializado. Sem injeção detectada; nenhuma credencial copiada.

## Atualização — ciclo 050 (2026-11-17T16:20Z)

- Âncora `github/dev@b3bfda505`; branch `feature/050-rate-limit-paths`; NNN 050 por inventário (feature.json apontava 049), nunca pelo nome do branch.
- Decisão A preservada; factory relida em `49f96e4a7bf36bd8c2ee2e81139d93851dfabcba` (7 worktrees), nada materializado.
- Ciclo 050 fechado: C25 resolvido — `classify_endpoint` em `rate_limit.rs` cobre os paths montados sob `/api/v1`; limites/janelas inalterados; 4 testes novos. Corrigi doc órfão (`# Errors`) e formatação durante a implementação.
- Gates: Rust 115 passed/0 failed/44 ignored, frontend 41/41, fmt/clippy/deny/build e `check_gate_integrity.py` PASS.
- Merges anteriores confirmados ao vivo: PR #262, #263, #264 MERGED; nenhum PR aberto no início deste ciclo.
- Próximo 80/20: N3 (4.0), C4 (3.75), C5 (2.08, decisão de dono), C6 (0.80, autorização SE).
- **[NV]** CI/PR/aprovações ao vivo após este ciclo; sem merge/auto-merge/tag/deploy/force-push nesta sessão.

## Atualização — ciclo 051 (2026-11-17T17:35Z)

- Âncora `github/dev@b3bfda505`; branch `feature/051-dead-invite-ui`; NNN 051 por inventário (feature.json apontava 050), nunca pelo nome do branch. Decisão A preservada.
- Factory relida em `ebe0cb86b14c932b3b0ee3ce805264686e906ac2` (7 worktrees); nada materializado.
- Ciclo 051 fechado: C4 resolvido pela via mínima — remoção da UI de convite sem backend; spec 002 marcada (não reescrita). Nenhuma decisão de autorização tomada.
- Gates: Rust 111 passed/0 failed/44 ignored, frontend 41/41, fmt/clippy/deny/build e `check_gate_integrity.py` PASS. `rg 'UserManager|users/invite' apps/frontend/src` → 0.
- PR #265 (ciclo 050) `OPEN`/`CLEAN` nesta base — não tocado. Sem merge/auto-merge/tag/deploy nesta sessão.
- Próximo 80/20: validar tag `osv-scan@v2` (6.0, validade **[NV]**), C5 (2.08, decisão de dono), N3 (1.5), C6 (0.80, autorização SE).
- **[NV]** CI/PR/aprovações ao vivo após este ciclo.

## Atualização — ciclo 052 (2026-11-17T23:44Z)

- Âncora `github/dev@01d822205`; branch `feature/052-osv-scan-ref-pin`; NNN 052 por `create-new-feature.sh --dry-run` (feature.json apontava 051, fechado).
- Decisão A preservada: CI GitHub Actions, CLI `gh`, gate `scripts/ci/check_gate_integrity.py`. Factory `d2bd95823cc5b4758b1c4cf5bd9133b20309ebb7` lida como fonte; scripts SDD executados em `/tmp` com baselines neutros, nada materializado no alvo.
- Ciclo 052 fechado: assess `go (scoped)` → spec/clarify/plan/checklist/tasks → analyze (conflito de SC IDs corrigido na fonte, rerun PASS) → implement → converge → validate R4 → release R7.
- Implementação: `.github/workflows/osv-scan.yml:14` `@v2` → `@v2.7.1` (1 linha). `__gitignore` ignora `.specify/queue/` (runtime).
- Gates: `check_gate_integrity.py` PASS (local + `--remote`); fmt/clippy/deny/build exit 0; test 105 passed/0 failed/51 ignored; frontend check 0/0, lint ok, 42/42, build ok.
- PR → `dev/`; merge deliberado somente após CI verde observada ao vivo (ADR-0003). Sem auto-merge/force-push/tag/deploy.
- **[NV]** CI/PR/aprovações ao vivo após este ciclo e execução real do job OSV.

## Atualização — ciclo 053 (2026-11-18T00:10Z)

- Âncora `github/dev@22f16d6ac`; branch `feature/053-db-gate-uncovered-legs`; NNN 053 por `create-new-feature.sh --dry-run` (feature.json apontava 051, fechado).
- Decisão A preservada: CI GitHub Actions, CLI `gh`, gate `scripts/ci/check_gate_integrity.py`. Factory `d2bd95823cc5b4758b1c4cf5bd9133b20309ebb7` lida como fonte; nada materializado.
- Ciclo 053 fechado: assess `go (scoped)` → spec/clarify/plan/checklist/tasks → analyze PASS → implement → converge → validate R4 → release R7.
- Implementação: `rust.yml` ganha legs `tasks`/`workspace` (`db::db_`, pisos 4/2); guardião valida 8 pisos / 49 total. Nenhum check renomeado.
- Gates: guardião PASS; `--list` 4/2; 8 legs com DB real isolado (`flora_053_verify`) → 50 testes; fmt/clippy/deny/build exit 0; test 105 passed/0 failed/51 ignored; frontend 42/42.
- PR → `dev/`; merge deliberado somente após CI verde observada ao vivo (ADR-0003). Sem auto-merge/force-push/tag/deploy.
- **[NV]** CI/PR/aprovações ao vivo após este ciclo e legs no runner do GitHub.

## Atualização — ciclo 054 (2026-11-18T01:13Z)

- Âncora `github/dev@dd982cadc`; branch `feature/054-db-env-fail-closed`; NNN 054 por `create-new-feature.sh --dry-run` (feature.json apontava 051, fechado).
- Decisão A preservada: CI GitHub Actions, CLI `gh`, gate `scripts/ci/check_gate_integrity.py`. Factory `d2bd95823cc5b4758b1c4cf5bd9133b20309ebb7` lida como fonte; nada materializado.
- Ciclo 054 fechado: assess `go (scoped)` → spec/clarify/plan/checklist/tasks → analyze PASS → implement → converge → validate R4 → release R7.
- Implementação: `rust.yml` com `:?` em `run_leg`; guardião exige env no bloco `db-tests`. Nenhum check renomeado; nenhum `.rs` tocado.
- Evidência: sem env → exit 1 antes do cargo; com DB isolado → 50 testes (8 legs); mutação sem env → guardião RED; gates locais exit 0.
- **Recuperação:** restart do servidor corrompeu um commit interrompido (objeto 0 byte) e o índice da worktree; ref restaurada ao último commit válido do reflog (`b9017755`), índice reconstruído com `read-tree HEAD`, objetos 0 byte removidos (sem conteúdo) e artefatos recommitados. Nenhum trabalho alheio alterado.
- PR → `dev/`; merge deliberado somente após CI verde observada ao vivo (ADR-0003). Sem auto-merge/force-push/tag/deploy.
- **[NV]** CI/PR/aprovações ao vivo após este ciclo e execução do step no runner.

## Decisão 80/20 — 2026-11-18T01:32Z (registrada antes do BLOCO 6)

- Critério explícito `(impacto × confiança) ÷ (esforço × risco)`, escalas 1–5, denominador declarado por candidato.
- **Escolhido: 055 — elevar piso `db-tests` de auth de 12 para 13.** `(4×5)/(2×1) = 10.0`. Evidência: `cargo test -p flora-tests 'contract::auth::db_' -- --list` → 13 testes; piso 12 em `rust.yml:107` e `check_gate_integrity.py:43`; 13/13 passaram com Postgres real no ciclo 053. Esforço 2 (duas linhas + texto 49→50), risco 1 (fortalecimento, sem rename de check).
- Alternativas: ADR drift 43→50 `(2×5)/(1×2)=5.0` (documentação de governança, fora de escopo); índice de research/PROGRESSO `(2×5)/(3×1)=3.33`; N3 `(4×3)/(3×4)=1.0`; dívidas de fase `(2×5)/(5×3)=0.67`; C5/C6 não autônomos (dono/SE).
- **NV**: CI/runner ao vivo; verificação do selecionador em andamento antes da implementação.

## Atualização — ciclo 055 (2026-11-18T01:49Z)

- Âncora `github/dev@d5d7ef5d`; branch `feature/055-auth-floor-thirteen`; NNN 055 por `create-new-feature.sh --dry-run` (feature.json apontava 051, fechado).
- Decisão 80/20 registrada neste arquivo antes do BLOCO 6: `(4×5)/(2×1)=10.0` — auth floor 12→13. Verificador isolado confirmou 13 testes e ausência de flake.
- Decisão A preservada: CI GitHub Actions, CLI `gh`, gate `scripts/ci/check_gate_integrity.py`. Factory `d2bd95823cc5b4758b1c4cf5bd9133b20309ebb7` lida como fonte; nada materializado.
- Ciclo 055 fechado: assess `go (scoped)` → spec/clarify/plan/checklist/tasks → analyze PASS → implement → converge → validate R4 → release R7.
- Implementação: `rust.yml` piso auth 13; guardião `FLOORS["auth"]=13` e texto 50 total. Diff 2 arquivos/3 linhas; nenhum teste tocado.
- Gates: guardião PASS 50 total; `--list` 13; leg auth DB real 13 passed; mutação lockstep RED; fmt/clippy/deny/build/test e frontend check/lint/42/42/build exit 0.
- PR → `dev/`; merge deliberado somente após CI verde observada ao vivo (ADR-0003). Sem auto-merge/force-push/tag/deploy.
- **[NV]** CI/PR/aprovações ao vivo e leg no runner do GitHub.

## Decisão 80/20 — 2026-11-18T02:11Z (registrada antes do BLOCO 6)

- Critério `(impacto × confiança) ÷ (esforço × risco)`, escalas 1–5, denominador por candidato.
- **Escolhido: 056 — criar `docs/PROGRESSO.md` e `docs/research/index.md`.** `(2×5)/(3×1) = 3.33` — maior candidato autônomo. Evidência: `find docs/research -type f` → 135 arquivos sem índice; `docs/PROGRESSO.md`, `docs/research/index.md` e `index.md` ausentes (confirmado por `test -f`); contagens de specs/assessments/validations/releases por `find`.
- **Escalado [NV], não autônomo:** ADR-0003 drift (texto 43 vs 8 pisos/50, `(2×5)/(1×2)=5.0`) exige aprovação de maintainer para alterar documento de governança (Constituição §Governance) — não alterado nesta sessão.
- Demais: N3 `(4×3)/(3×4)=1.0`; dívidas de fase `(2×5)/(5×3)=0.67`; C5/C6 dependem de dono/SE.
- HEAD da factory como fonte desta sessão: `046e1f2a8ce96a42a04b7ea3735da0251e7b1cef` (mutou desde `d2bd958`; nada transplantado).

## Atualização — ciclo 056 (2026-11-18T02:29Z)

- Âncora `github/dev@94fcf19ca`; branch `feature/056-docs-research-index`; NNN 056 por `create-new-feature.sh --dry-run` (feature.json apontava 051, fechado).
- Decisão 80/20 registrada neste arquivo antes do BLOCO 6: `(2×5)/(3×1)=3.33` — índice de research + PROGRESSO. ADR-0003/0006 escalados **[NV]** (aprovação de maintainer).
- Factory fonte desta sessão `046e1f2a8ce96a42a04b7ea3735da0251e7b1cef` (mutou desde `d2bd958`); nada transplantado.
- Ciclo 056 fechado: assess `go (scoped)` → spec/clarify/plan/checklist/tasks → analyze PASS → implement → converge → validate R4 → release R7.
- Implementação: `docs/research/index.md` (135 entradas, 135 links válidos, idempotente) e `docs/PROGRESSO.md` (nota datada, contagens `find`, **[NV]** inline). Correções pós-verificador com revalidação PASS.
- Gates: guardião PASS 50 total; fmt/clippy/deny/build/test exit 0; frontend check 0/0, lint ok, 42/42, build ok.
- PR → `dev/`; merge deliberado somente após CI verde observada ao vivo (ADR-0003). Sem auto-merge/force-push/tag/deploy.
- **[NV]** CI/PR/aprovações ao vivo, valor atual de feature.json e ADRs.

## Decisão 80/20 — 2026-11-18T02:43Z (registrada antes do BLOCO 6)

- Critério `(impacto × confiança) ÷ (esforço × risco)`, escalas 1–5, denominador por candidato.
- **Escolhido: 057 — guardião determinístico computa o total de pisos a partir de `FLOORS`.** `(3×5)/(2×1) = 7.5`, maior candidato autônomo. Evidência: `scripts/ci/check_gate_integrity.py:120` imprime literal `"all eight db contract floors intact (50 total)"`; o número foi corrigido manualmente em 052 (43→49), 053 (49→...), 054 (49→50), 055 (→50) — drift recorrente. `FLOORS` já é a fonte da verdade.
- **Escalado [NV]:** ADR-0003/0006 (drift 43 vs 50, 5.0) — exige aprovação de maintainer para documento de governança. Root `index.md` (2.5), local-false-positive (1.875), N3 (1.0), dívidas de fase (0.67).
- HEAD da factory como fonte desta sessão: `38f682663f0121ec178bac592216501ad9fce8c3` (mutou desde `046e1f2a`); nada transplantado.

## Atualização — ciclo 057 (2026-11-18T02:48Z)

- Âncora `github/dev@97838cd9c`; branch `feature/057-dynamic-floor-total`; NNN 057 por `create-new-feature.sh --dry-run` (feature.json apontava 051, fechado).
- Decisão 80/20 registrada neste arquivo antes do BLOCO 6: `(3×5)/(2×1)=7.5` — derivar total de `FLOORS`. ADR-0003/0006 escalados **[NV]** por aprovação de maintainer.
- Factory fonte desta sessão `38f682663f0121ec178bac592216501ad9fce8c3`; nada transplantado.
- Ciclo 057 fechado: assess `go (scoped)` → spec/clarify/plan/checklist/tasks → analyze PASS → implement → converge → validate R4 → release R7.
- Implementação: 1 linha em `scripts/ci/check_gate_integrity.py:120` (f-string com `len(FLOORS)`/`sum(FLOORS.values())`). Saída `all 8 ... (50 total)`; mutação 9 pisos → 54.
- Verificador isolado PASS 5/5; gates: guardião PASS, fmt/clippy/deny/build/test exit 0, frontend 42/42.
- PR → `dev/`; merge deliberado após CI verde observada ao vivo (ADR-0003). Sem auto-merge/force-push/tag/deploy.
- **[NV]** CI/PR/aprovações ao vivo e ADRs.

## Decisão 80/20 — 2026-11-18T03:02Z (registrada antes do BLOCO 6)

- Critério `(impacto × confiança) ÷ (esforço × risco)`, escalas 1–5, denominador por candidato.
- **Escolhido: 058 — criar `index.md` na raiz.** `(1×5)/(2×1) = 2.5`, maior candidato autônomo. Evidência: `test -f index.md` → ausente; `OBJETIVO.md`/`ROADMAP.md`/`docs/PROGRESSO.md` registram a ausência; `docs/research/index.md` e `docs/PROGRESSO.md` já existem (ciclo 056) e podem ser linkados.
- **Escalado [NV]:** ADR-0003/0006 (drift 43 vs 50, 5.0) — exige aprovação de maintainer para documento de governança. Demais: falso positivo local 1.875, N3 1.0, dívidas de fase 0.67, C5/C6 não autônomos.
- HEAD da factory como fonte desta sessão: `38f682663f0121ec178bac592216501ad9fce8c3`; nada transplantado.

## Atualização — ciclo 058 (2026-11-18T03:08Z)

- Âncora `github/dev@58921a337`; branch `feature/058-root-doc-index`; NNN 058 por `create-new-feature.sh --dry-run` (feature.json apontava 051, fechado).
- Decisão 80/20 registrada neste arquivo antes do BLOCO 6: `(1×5)/(2×1)=2.5` — `index.md` raiz. ADR-0003/0006 escalados **[NV]** por aprovação de maintainer.
- Factory fonte `38f682663f0121ec178bac592216501ad9fce8c3`; nada transplantado.
- Ciclo 058 fechado: assess `go (scoped)` → spec/clarify/plan/checklist/tasks → analyze PASS → implement → converge → validate R4 → release R7.
- Implementação: `index.md` (26 linhas, 8 links, [NV]); duplicação de conteúdo apontada pelo verificador foi corrigida e revalidada.
- Gates: guardião PASS; fmt/clippy/deny/build/test exit 0; frontend 42/42.
- PR → `dev/`; merge deliberado após CI verde observada ao vivo (ADR-0003). Sem auto-merge/force-push/tag/deploy.
- **[NV]** CI/PR/aprovações ao vivo e ADRs.

## Decisão 80/20 — 2026-11-18T03:24Z (registrada antes do BLOCO 6)

- Critério `(impacto × confiança) ÷ (esforço × risco)`, escalas 1–5, denominador por candidato.
- **Escolhido: 059 — falhar localmente os contratos DB quando a env de Postgres estiver ausente.** `(3×5)/(4×2) = 1.875`, maior candidato autônomo restante. Evidência: 9 `return Ok(None)` em `flora-tests/src/contract/*.rs` (7 com `eprintln!` de "skipping", 2 sem) e 50 `return Ok(())` — `cargo test --ignored` sem env reporta 50 passes sem asserção. CI já é fail-closed (054); o defeito é local.
- **Escalado [NV]:** ADR-0003/0006 (5.0), aprovação de maintainer pendente. N3 1.0; dívidas de fase 0.67; C5/C6 não autônomos.
- HEAD da factory como fonte desta sessão: `1083d3212b595d56b15bee1186708ba34b7ea7e4` (mutou desde `38f68266`); nada transplantado.

## Atualização — ciclo 059 (2026-11-18T03:31Z)

- Âncora `github/dev@2730fd2dd`; branch `feature/059-db-tests-fail-local`; NNN 059 por `create-new-feature.sh --dry-run` (feature.json apontava 051, fechado).
- Decisão 80/20 registrada neste arquivo antes do BLOCO 6: `(3×5)/(4×2)=1.875` — falha local sem env. ADR-0003/0006 escalados **[NV]** por aprovação de maintainer.
- Factory fonte `1083d3212b595d56b15bee1186708ba34b7ea7e4`; nada transplantado.
- Ciclo 059 fechado: assess `go (scoped)` → spec/clarify/plan/checklist/tasks → analyze PASS → implement → converge → validate R4 → release R7.
- Implementação: 9 `bail!` em 8 arquivos `flora-tests/src/contract/`; fmt aplicado; 50 chamadores intactos.
- Evidência: sem env exit 101; DB isolado 50 passed; verificador 5/5; gates exit 0.
- PR → `dev/`; merge deliberado após CI verde observada ao vivo (ADR-0003). Sem auto-merge/force-push/tag/deploy.
- **[NV]** CI/PR/aprovações ao vivo e ADRs.

## Decisão 80/20 — 2026-11-18T03:48Z (registrada antes do BLOCO 6)

- Critério `(impacto × confiança) ÷ (esforço × risco)`, escalas 1–5, denominador por candidato.
- **Escolhido: 060 — refresh datado das contagens verificadas em `docs/PROGRESSO.md`.** `(2×5)/(2×1) = 5.0`, maior candidato autônomo. Evidência: nota de 02:23Z registra specs 47/202, assessments 44/175, validations 42/43, releases 42/42; `find` agora → specs 50/224, assessments 47/192, validations 46/47, releases 46/46 (ciclos 057–059). Histórico preservado: nova nota append-only, sem reescrever a anterior.
- **Escalado [NV]:** ADR-0003/0006 (5.0), aprovação de maintainer. N3 `(4×3)/(3×4)=1.0` envolve FK composto e risco de órfãos — sob análise; não iniciado. C5/C6 dependem de dono/SE.
- HEAD da factory como fonte desta sessão: `0cb34c4d0b020b4b249a325ff90fe130c179d00f` (mutou desde `1083d321`); nada transplantado.

## Atualização — ciclo 060 (2026-11-18T03:54Z)

- Âncora `github/dev@262ac042f`; branch `feature/060-refresh-verified-counts`; NNN 060 por `create-new-feature.sh --dry-run` (feature.json apontava 051, fechado).
- Decisão 80/20 registrada neste arquivo antes do BLOCO 6: `(2×5)/(2×1)=5.0` — refresh de contagens. ADR-0003/0006 escalados **[NV]**; N3 escalado (FK com órfãos [NV], ADR-0006/SE).
- Factory fonte `0cb34c4d0b020b4b249a325ff90fe130c179d00f`; nada transplantado.
- Ciclo 060 fechado: assess `go (scoped)` → spec/clarify/plan/checklist/tasks → analyze PASS → implement → converge → validate R4 → release R7.
- Implementação: apêndice append-only em `docs/PROGRESSO.md` (37+/0−), com correção 03:52Z; contagens conferidas 12/12 por `find`; verificador 6/6.
- Gates: guardião PASS; fmt/clippy/deny/build/test exit 0; frontend 42/42.
- PR → `dev/`; merge deliberado após CI verde observada ao vivo (ADR-0003). Sem auto-merge/force-push/tag/deploy.
- **[NV]** CI/PR/aprovações ao vivo, ADRs e dados para N3.

## Decisão 80/20 — 2026-11-18T04:05Z (registrada antes do BLOCO 6)

- Critério `(impacto × confiança) ÷ (esforço × risco)`, escalas 1–5, denominador por candidato.
- **Escolhido: 061 — remover código morto do circuit-breaker.** `(2×5)/(3×2) = 1.67`, maior candidato autônomo. Evidência: `flora-core/src/utils/circuit_breaker.rs` (68 linhas) nunca declarado em `utils/mod.rs` (só `jwt`/`pkce`); campos `circuit_breaker_threshold`/`circuit_breaker_recovery_secs` em `config/messaging.rs:19,21,33,34` sem uso; `Error::CircuitBreakerOpen` em `error.rs:181,365` referenciado apenas pelo arquivo morto. Figment não usa `deny_unknown_fields` — remover campos não quebra env extraneous. Alinhado ao Princípio I (debloat).
- **Escalados [NV]:** ADR-0003/0006 (maintainer), N3 (SE/FK), C5/C6 (dono). Dívidas de fase exigiriam forjar validate/release históricos — não executado.
- HEAD da factory como fonte desta sessão: `0cb34c4d0b020b4b249a325ff90fe130c179d00f`; nada transplantado.

## Atualização — ciclo 061 (2026-11-18T04:11Z)

- Âncora `github/dev@7ed232c46`; branch `feature/061-dead-circuit-breaker`; NNN 061 por `create-new-feature.sh --dry-run` (feature.json apontava 051, fechado).
- Decisão 80/20 registrada neste arquivo antes do BLOCO 6: `(2×5)/(3×2)=1.67` — remover circuit-breaker morto. ADR-0003/0006, N3 e C5/C6 escalados **[NV]**; dívidas de fase não forjadas.
- Factory fonte `0cb34c4d0b020b4b249a325ff90fe130c179d00f`; nada transplantado.
- Ciclo 061 fechado: assess `go (scoped)` → spec/clarify/plan/checklist/tasks → analyze PASS → implement → converge → validate R4 → release R7.
- Implementação: 3 arquivos (79 remoções/0 inserções) — arquivo morto excluído, campos de config e variante de erro removidos.
- Verificação: grep 0; verificador 6/6; guardião PASS; fmt/clippy/deny/build/test e frontend 42/42 exit 0.
- PR → `dev/`; merge deliberado após CI verde observada ao vivo (ADR-0003). Sem auto-merge/force-push/tag/deploy.
- **[NV]** CI/PR/aprovações ao vivo e escalonamentos.

## Decisão 80/20 — 2026-11-18T04:26Z (registrada antes do BLOCO 6)

- Critério `(impacto × confiança) ÷ (esforço × risco)`, escalas 1–5, denominador por candidato.
- **Escolhido: 062 — registro único de escalonamentos + estado verificado do OSV.** `(2×5)/(2×1) = 5.0`, maior candidato autônomo. Evidência: ADR-0003/0006 (texto 43 vs 50), N3 (FK com órfãos **[NV]**, ADR-0006/SE) e C5/C6 (dono/SE) são reavaliados a cada sessão sem registro consolidado; OSV workflow `active` (`gh api`, created 2026-11-16) com **0 runs** e cron semanal (`37 14 * * 1`), portanto ainda sem execução para validar o pin de 052.
- **Não executado:** ADR/N3/C5/C6 — exigem maintainer/SE/dono; dívidas de fase — exigiriam forjar artefatos históricos.
- HEAD da factory como fonte desta sessão: `4a5de2ce218fa253a06de313c8008aea78aab351` (mutou desde `0cb34c4d`); nada transplantado.

## Registro de escalonamento — 2026-11-18T04:29Z (append-only)

Tabela canônica de itens que **não** podem ser executados autonomamente.
Nenhum deles foi iniciado; aprovações permanecem **[NV]**.

| Item | Evidência | Bloqueio | Ação necessária | Status |
|---|---|---|---|---|
| ADR-0003/0006 (texto "43") | `docs/adr/0003:19`, `docs/adr/0006:10,52`; gate imprime 50 derivado de `FLOORS` | Constituição §Governance: emenda exige maintainer | aprovar atualização dos números | escalado **[NV]** |
| N3 (FK `memberships.role_id`) | `20240818000001_init_schema.sql:33,40-49`; órfãos **[NV]**; `docs/adr/0006:27-31` | DDL em produção + possíveis dados órfãos | verificar órfãos e autorizar DDL/limpeza via SE | escalado **[NV]** |
| C5 (handlers RBAC CRUD) | `flora-api/src/routes/rbac.rs` placeholders | decisão de autoridade (dono) | definir quem pode criar/atribuir papéis | escalado **[NV]** |
| C6 (RLS policies) | `20240818000001_init_schema.sql:196-215` (RLS enable, 0 policies); ADR-0005/0006 | autorização SE para rollout | aprovar política fail-closed | escalado **[NV]** |

**OSV (verificado ao vivo 2026-11-18T04:25Z via `gh api`):** workflow
`osv-scan.yml` `state=active`, `id=420259367`, criado em 2026-11-16T11:04:49-04:00,
**0 runs**; agendamento `cron: '37 14 * * 1'` (segunda-feira) + `workflow_dispatch`.
O pin `@v2.7.1` (ciclo 052) ainda não tem execução que o valide — **[NV]**
até a próxima segunda-feira. Nenhum dispatch foi disparado nesta sessão.

## Decisão 80/20 — 2026-11-18T04:45Z (registrada antes do BLOCO 6)

- Critério `(impacto × confiança) ÷ (esforço × risco)`, escalas 1–5, denominador por candidato.
- **Escolhido: 063 — validar o pin `@v2.7.1` do OSV via `workflow_dispatch`.** `(2×5)/(2×2) = 2.5`, único candidato autônomo restante. Evidência: workflow `active`, 0 runs desde 2026-11-16, cron semanal; o [NV] de 052 só fecha com execução real. `workflow_dispatch` é gatilho declarado no próprio workflow; não é merge/force-push/deleção.
- **Escalados:** ADR-0003/0006 (maintainer), N3 (SE), C5/C6 (dono) — ver tabela canônica em `STATE.md`. Dívidas de fase não forjadas.
- HEAD da factory como fonte desta sessão: `b5bc7265d7fe6efaa316c54a54eed1c3ce1e71bc`; nada transplantado.

## Validação do pin OSV — 2026-11-18T04:47Z (append-only)

Fecha o **[NV]** registrado no ciclo 052 e no apêndice de 04:29Z: o pin
`@v2.7.1` foi validado por execução real, não apenas por análise estática.

- Gatilho: `gh workflow run osv-scan.yml --repo MDMV-Laboratorio-de-Solucoes-Digitais/flora --ref dev` (declarado no próprio workflow).
- Run: `databaseId=44239662140`, `headBranch=dev`, `status=completed`,
  `conclusion=success`, `createdAt=2026-11-18T04:46:43Z`,
  `updatedAt=2026-11-18T04:47:13Z`,
  URL: https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/actions/runs/44239662140.
- Etapas observadas até conclusão: checkout, setup, `osv-scanner-reporter`,
  upload de artefato, upload para code-scanning — todas com ✓.
- Interpretação: o workflow reutilizável resolvel `@v2.7.1` e executa; o sinal
  advisory de supply-chain está operacional. `fail-on-vuln: false` permanece
  configurado, portanto `success` não significa "zero vulnerabilidades" —
  apenas que o scan e o upload concluíram.
- Anotação informativa do runner: label `ubuntu-latest` migrará para Ubuntu 26
  em outubro/2026 — impacto futuro **[NV]**, fora deste ciclo.
- Nota anterior (04:29Z) permanece como registro histórico; esta a corrige.

## Autorização SE e decisão 80/20 — 2026-11-18T11:13Z (registrada antes do BLOCO 6)

- O Software Engineer autorizou, para N3: (1) camada 1 em código (org-scoping de resolução de papéis); (2) `UNIQUE(organization_id, id)` em `roles`; (3) auditoria read-only de órfãos/mismatch; (4) FK composto `(organization_id, role_id) → roles(organization_id, id)` com `ON DELETE RESTRICT` **se** a auditoria estiver limpa; (5) se houver sujeira, retornar com os dados para escolha de limpeza.
- Auditoria read-only executada em `flora` (local) às 11:12Z: `orfaos=0`, `cross_org=0`, `memberships=3`, `roles=3`. **Produção não auditada — [NV]**; a migration terá pré-voo `RAISE EXCEPTION` para falhar fechado se houver dados inválidos no deploy.
- Critério `(impacto × confiança) ÷ (esforço × risco)` = `(4×5)/(5×3) = 1.33`, candidato autorizado de maior prioridade. ADR-0003/0006 (patch documental), C5 (`RoleWrite`) e C6 (desenho de canário, sem produção) ficam autorizados e enfileirados em ciclos separados.
- HEAD da factory como fonte desta sessão: `ce3d42132edb9466b75eab968be775ebdea38985`; nada transplantado.

## Decisão 80/20 (autorização SE) — 2026-11-18T13:04Z (antes do BLOCO 6)

- Critério `(impacto × confiança) ÷ (esforço × risco)`, escalas 1–5, denominador por candidato.
- **Escolhido: 065 — alinhar cifras dos ADR-0003/0006 ao gate atual.** `(2×5)/(1×1) = 10.0`. Autorização SE explícita na conversa: `13/4/8/8/5/6/4/2 — total 51` (o SE escreveu "total 50" com base em STATE anterior; a cifra real após o ciclo 064 é 51 — registrar a correção com evidência do gate).
- Evidência: `docs/adr/0003:19` ("12/4/8/8/5/6 — total 43"), `docs/adr/0006:10,52` ("piso 43"); gate imprime `8 pisos / 51 total` derivado de `FLOORS`.
- Demais autorizados enfileirados: C6 canário/desenho (3.33), C5 `RoleWrite` (2.5).
- HEAD da factory como fonte desta sessão: `c81f0f8191d9dfa1285001bdd45f2a8fddd8dac3`; nada transplantado.

## Fechamento do escalonamento ADR — 2026-11-18T13:09Z (append-only)

O item `ADR-0003/0006` da tabela de escalonamento foi **autorizado pelo SE e
concluído** no ciclo 065: citações de piso alinhadas a
`13/4/8/8/5/6/4/2 — total 51`. O SE citou 50 com base no estado anterior ao
ciclo 064 (workspace 2→3); o valor real do gate é 51 e foi registrado.
A linha histórica da tabela permanece intacta; este apêndice a corrige.
Itens ainda autorizados e pendentes: C5 (`RoleWrite`) e C6 (canário RLS, sem produção).

## Decisão 80/20 (autorização SE) — 2026-11-18T14:38Z (antes do BLOCO 6)

- Critério `(impacto × confiança) ÷ (esforço × risco)`, escalas 1–5, denominador por candidato.
- **Escolhido: 066 — implementar CRUD de papéis com `RoleWrite` dedicada.** `(4×5)/(4×2) = 2.5`, último item de código autorizado. SE decidiu: permissão `RoleWrite` dedicada; `OrgAdmin` a possui habilitada por padrão; papéis `is_builtin` imutáveis (premissa registrada). C6 (canário RLS) segue como documento, sem produção.
- Evidência: `flora-api/src/routes/rbac.rs:131-164` — quatro handlers placeholder que retornam strings; `GET /roles` já é real (ciclo 042).
- HEAD da factory como fonte desta sessão: `c81f0f8191d9dfa1285001bdd45f2a8fddd8dac3`; nada transplantado.

## Fechamento do escalonamento C5 — 2026-11-18T14:50Z (append-only)

Item `C5` da tabela de escalonamento **autorizado pelo SE e concluído** no ciclo
066: permissão `RoleWrite` dedicada, `OrgAdmin` mantida por padrão e papéis
`is_builtin` imutáveis. Handlers placeholder substituídos por CRUD real.
A linha histórica da tabela permanece; este apêndice a corrige.
Item pendente autorizado: C6 (desenho de canário RLS, sem produção).

## Decisão 80/20 (modo autônomo) — 2026-11-18T15:49:43Z (registrada antes do BLOCO 6)

- Critério `E = (impacto × confiança) ÷ (esforço × risco)`, escalas 1–5, denominador explícito por candidato.
- **Escolhido: 067 — C6: desenho de canário RLS com rollback, sem habilitação em produção.** `(5×5)/(3×1) = 8.33`.
- Autorização: SE já autorizou C6 (entradas 13:04Z / 14:38Z / 14:50Z). Escopo = documento + artefatos SDD; **sem** tocar produção, **sem** required checks, **sem** policies/FORCE em runtime (ADR-0006 §1–3).
- Evidência local: 11 tabelas com `ENABLE ROW LEVEL SECURITY` porém `0 CREATE POLICY`, `0 set_config`, `0 papéis de DB`, `0 wrapper de transação`; ADR-0005 (desenho fail-closed provado em DB descartável) e ADR-0006 (promoção em duas etapas, rollback sem dado destrutivo).
- Ranqueamento: C6 `8.33`; refresh de docs verificado `5.0`; contrato RBAC real `3.0`; remoção de stubs `0.67`; fiação Meilisearch `0.27`.
- CI: PR #285 com 6 checks verdes e gate `check_gate_integrity.py` PASS (8 pisos / 51) — "elevar a CI" não é candidato nº 1.
- Âncora: `feature.json` (runtime, não versionado) congela `specs/051-dead-invite-ui`; `check-prerequisites.sh` ausente no alvo. `NNN = máximo(specs) + 1 = 067`, por evidência determinística de `specs/`. Divergência registrada.
- HEAD da factory como fonte: `c81f0f8191d9dfa1285001bdd45f2a8fddd8dac3`; nada transplantado como autoridade (scripts SDD materializados apenas em runtime, sem baseline).
- **[NV]**: status remoto/CI futuro, prova A/B em app real, produção.

## Execução do ciclo 067 — 2026-11-18T15:53:58Z

- Unidade: 1 agent + worktree `.specify/queue/worktrees/c6-canary-rls` + branch `feature/067-c6-canary-rls-design`; ledger `active` registrado.
- Entregável: `docs/research/2026-11-18-067-c6-canary-rls-design.md`; refresh append-only de `PROGRESSO.md` e `research/index.md`.
- Nenhuma alteração em código, workflows, migrações, ADRs, constituição, produção ou required checks.
## Decisão 80/20 (modo autônomo) — 2026-11-19T01:58Z (registrada antes do BLOCO 6)

- Critério `E = (impacto × confiança) ÷ (esforço × risco)`, escalas 1–5, denominador explícito por candidato.
- **Escolhido: 068 — refresh verificado de documentação.** `(2×5)/(2×1) = 5.00`, maior candidato autônomo.
- Evidência determinística (`find`, 2026-11-19T01:56Z): `specs/` 58 dirs / 280 arquivos, assessments 55, validations 54, releases 54, bugs 4, research 138. `docs/research/index.md:14-19` afirma 202/175/43/42/12 (copiado de `PROGRESSO.md:17`); `docs/PROGRESSO.md:88-90` afirma validations/releases 53; `OBJETIVO.md:3,39` e `ROADMAP.md:3` param em 033/046. Gate autoritativo PASS (8 pisos/51); `dev` local == `github/dev@cbad031b5`; 0 PRs abertos; últimos 4 runs verdes.[NV] para CI futuro.
- Ranqueamento completo: retro-indexação 047–067 3.75; contrato RBAC vácuo 2.50; stub AuthService morto 2.50; DAG duplicatas legadas 0.83. Emenda da constituição (SolidJS vs Svelte 5, PGMQ obrigatório) pontua 7.50 mas **exige aprov maintainer** (Constituição §Governance) — escalada **[NV]**, não executada. CI não é candidato nº 1 (saudável ao vivo).
- Âncora: `feature.json` (runtime/gitignored) congela `specs/051-dead-invite-ui`; `check-prerequisites.sh --json` retorna 051 com `AVAILABLE_DOCS:[]`. `NNN = máximo(specs)+1 = 068` por evidência determinística de `specs/`. Divergência registrada, sem reescrever âncora alheia.
- HEAD da factory como fonte: `03f274148a5e3afd6970eb02aa4577e4a4bfba43`; nada transplantado como autoridade (scripts SDD materializados em `/tmp/opencode/sdd-checks` somente para leitura/gates).
- Escopo: documentação + 1 comentário obsoleto em `flora-api/src/routes/rbac.rs:4-5` (diz "placeholders" onde o código é real desde o ciclo 066). Sem mudança de comportamento, workflows, required checks, migrações ou produção.

## Execução do ciclo 068 — 2026-11-19T01:58Z (append-only)

- Unidade: 1 agente + worktree `.specify/queue/worktrees/verified-docs-refresh` + branch `feature/068-verified-docs-refresh`; ledger `active` registrado.
- Entregáveis: contagens corrigidas em `docs/research/index.md`, nota datada em `docs/PROGRESSO.md`, intervalo 001–067 em `OBJETIVO.md`/`ROADMAP.md`, comentário corrigido em `flora-api/src/routes/rbac.rs`, artefatos SDD completos (assess 5, spec 8, validate, release).
- `analyze` (READ-ONLY) encontrou SC-001/002/003 ausentes em `plan.md`; corrigido na fonte e reexecutado → `go=True`, 0 erros. `converge.md` append-only.
- Nenhuma alteração em workflows, migrations, ADRs, constituição, required checks ou produção. Emenda constitucional e indexação 047+ permanecem escaladas/adiviadas, não executadas.
- **[NV]** CI futura, Forgejo, produção e aprovações; merge deliberado somente após CI verde observada ao vivo (ADR-0003).

## Fechamento pós-merge — 2026-11-19T02:17:21Z (ciclo 068; append-only)

- PR **#287** `MERGED` ao vivo às `02:17:21Z`; merge commit `0d1a83f540f899a1cc11777132ef76804a384362`. `mergeStateStatus=CLEAN` imediatamente antes do merge; nenhum auto-merge, force-push ou aprovação simulada.
- Checks observados ao vivo: `frontend-build` pass, `rust-build` pass, `db-tests` pass, `dependency-review` pass no run do PR (o run de push marca `skipping`, permitido pela ADR-0003); informativos `e2e-browser` e `supply-chain-vet` pass.
- Âncora final: `dev` local = `github/dev@0d1a83f54`. Worktree de feature removida, branch local apagada, branch remota removida pelo GitHub na merge e ref de tracking podado com `fetch --prune`. 0 stashes, 0 branches de feature.
- Gates locais: autoritativo local/`--remote` PASS; fmt/clippy/deny/build exit 0; `cargo test --workspace` 106 passed/52 ignored; frontend check 0/0, lint ok, 42/42, build ok. Verificador isolado PASS (6/6 e 5/5, nenhum nit).
- Fábrica fonte `03f274148a5e3afd6970eb02aa4577e4a4bfba43` — lida, nunca modificada; trabalho em voo da factory (9 stashes, dirty, feature.json→specs/123, validate.md) **não transplantado**.
- Dívidas: indexação retroativa 047–067 (próximo 80/20, E=3.75); contrato RBAC vácuo (2.50); stub `AuthService` (2.50); duplicatas legadas de T-ID (0.83); emenda da constituição escalada **[NV]** (aprov maintainer). CI futura, Forgejo, produção e aprovações: **[NV]**.
## Decisão 80/20 (modo autônomo) — 2026-11-19T02:35Z (registrada antes do BLOCO 6)

- Critério `E = (impacto × confiança) ÷ (esforço × risco)`, escalas 1–5, denominador explícito por candidato.
- **Escolhido: 069 — corrigir afirmação falsa de dívida em `docs/research/index.md`.** `(2×5)/(1×1) = 10.00`.
- Evidência determinística: `re.findall(r'\]\(([^)]+\.md)\)', index.md)` comparado a `find docs/research -maxdepth 1 -name '*.md' ! -name index.md` → **137 arquivos, 137 links, 0 faltantes**. As seções (`3/124/8/2`) somam 137. A nota em `docs/research/index.md:172-179` afirma que o índice cobre apenas até a entrada 046 e que 047+ está pendente — afirmação falsa e enganosa para agentes. Correção por apêndice datado, sem reescrever histórico.
- Ranqueamento: constituição (7.50) escalada **[NV]** por exigir maintainer; RBAC vácuo 2.50; stub AuthService 2.50; duplicatas DAG 0.83; backfill 047–067 **eliminado por evidência** (0 faltantes). CI não é candidato: 0 PRs abertos, `dev == github/dev@cbad031b5` → `c8d4fb2e3`, runs verdes.
- Âncora: `feature.json` (runtime/gitignored) congela `specs/051-dead-invite-ui`; `check-prerequisites.sh --json` retorna 051 com `AVAILABLE_DOCS:[]`. `NNN = máximo(specs)+1 = 069` por `--dry-run`. O branch `feature/069-state-closure` da sessão anterior foi bookkeeping sem `specs/069-*`; esta é a primeira spec 069 — divergência registrada, sem renumerar trabalho alheio.
- HEAD da factory como fonte: `03f274148a5e3afd6970eb02aa4577e4a4bfba43`; nada transplantado como autoridade.
- Escopo: 1 arquivo de documentação + artefatos do ciclo + `STATE.md`. Sem código, workflow, gate, ADR, constituição ou produção.

## Execução do ciclo 069 — 2026-11-19T02:35Z (append-only)

- Unidade: 1 agente + worktree `.specify/queue/worktrees/research-index-truth` + branch `feature/069-research-index-truth`; ledger `active` registrado.
- Entregável: apêndice corretivo em `docs/research/index.md` com verificação 137/137 (`missing=[]`), mantendo todas as notas anteriores intactas.
- Eliminação por evidência: o candidato "backfill 047–067" não existe — 137 arquivos, 137 links, 0 faltantes. O resíduo real é de prefixo de ciclo nos títulos, fora de escopo.
- `analyze` (READ-ONLY) PASS na 1ª execução; `converge.md` append-only.
- Nenhuma alteração em código, workflows, gates, ADRs, constituição ou produção.
- **[NV]** CI futura, Forgejo, produção e aprovações; merge deliberado somente após CI verde observada ao vivo (ADR-0003).

## Fechamento pós-merge — 2026-11-19T02:49:40Z (ciclo 069; append-only)

- PR **#289** `MERGED` ao vivo às `02:49:40Z`; merge commit `74a770686092031bfae2dc0ea710d9c844cb4b08`. `mergeStateStatus=CLEAN` confirmado antes do merge; sem auto-merge, force-push ou aprovação simulada.
- Checks observados ao vivo: `frontend-build`, `rust-build`, `db-tests`, `dependency-review` pass (no run do PR); informativos `e2e-browser` e `supply-chain-vet` pass. `dependency-review skipping` apenas no run de push, permitido pela ADR-0003.
- Âncora final: `dev` local = `github/dev@74a770686`. Worktree de feature removida, branch local apagada, branch remota removida pelo GitHub e ref podado. 0 stashes, 0 branches de feature, 1 worktree limpa.
- Gates locais: autoritativo local/`--remote` PASS; fmt/clippy/deny/build exit 0; `cargo test --workspace` 106 passed/0 failed/52 ignored; frontend 0/0, lint ok, 42/42, build ok. Verificador isolado PASS 5/5.
- Evidência central: `docs/research/index.md` tem 137 arquivos / 137 links / `missing=[]` — a dívida 047+ era falsa; o resíduo é apenas de prefixo de ciclo nos títulos, não corrigido por inferência.
- Fábrica fonte `03f274148a5e3afd6970eb02aa4577e4a4bfba43` — lida, nunca modificada; 9 stashes/2 worktrees em voo **não transplantados**.
- Dívidas: contrato RBAC vácuo e stub `AuthService` (2.50 cada), duplicatas legadas de T-ID (0.83), renomeação de títulos sem prefixo de ciclo; emenda da constituição escalada **[NV]** (aprov maintainer). CI futura, Forgejo, produção e aprovações: **[NV]**.
## Decisão 80/20 (modo autônomo) — 2026-11-19T02:58Z (registrada antes do BLOCO 6)

- Critério `E = (impacto × confiança) ÷ (esforço × risco)`, escalas 1–5, denominador explícito por candidato.
- **Escolhido: 070 — substituir o contrato RBAC vácuo por contratos DB-gated reais.** `(3×5)/(3×2) = 2.50`.
- Evidência: `flora-tests/src/contract/rbac.rs:3-7` contém apenas `Ok(())`; os handlers de `flora-api/src/routes/rbac.rs:168-320` são reais desde o ciclo 066 (`RoleWrite || OrgAdmin`, built-ins imutáveis, escopo pela sessão). Padrão a seguir: `flora-tests/src/contract/workspace.rs` (contratos `#[ignore]` + env `FLORA_DATABASE__POSTGRES_URL`, fail-closed desde o ciclo 059). Postgres local disponível (`pg_isready` OK).
- Ranqueamento: AuthService stub `(2×5)/(2×2)=2.50` (empate, menor impacto); renomeação de 124 títulos `(2×5)/(4×1)=2.50` (maior esforço, sem ganho de correção); duplicatas T-ID `(2×5)/(4×3)=0.83`; emenda constitucional `(3×5)/(1×2)=7.50` escalada **[NV]** por aprov maintainer. CI não é candidato: 0 PRs abertos e `dev == github/dev@0c7890ef4`.
- Âncora: `feature.json` (runtime/gitignored) congela `specs/051-dead-invite-ui`; `check-prerequisites.sh --json` retorna 051 com `AVAILABLE_DOCS:[]`. `NNN = máximo(specs)+1 = 070` por `--dry-run`. O branch `feature/070-state-closure` da sessão anterior foi bookkeeping sem `specs/070-*`; esta é a primeira spec 070 — divergência registrada, sem renumerar trabalho alheio.
- HEAD da factory como fonte: `5cc29f8738b4d9c79ac4c451a6ab0c9ebb62f351` (mutou desde `03f2741`; 9 stashes/27 linhas dirty **não transplantadas**); scripts SDD materializados apenas em `/tmp/opencode/sdd-checks3`.
- Escopo: 1 arquivo de teste (`flora-tests/src/contract/rbac.rs`) + artefatos do ciclo + `STATE.md`. Sem mudança de comportamento em produção, workflows, gates, ADRs ou constituição.

## Execução do ciclo 070 — 2026-11-19T03:02Z (append-only)

- Unidade: 1 agente + worktree `.specify/queue/worktrees/rbac-contract` + branch `feature/070-rbac-contract`; ledger `active` registrado.
- Entregável: `flora-tests/src/contract/rbac.rs` — stub `Ok(())` substituído por 3 contratos DB-gated (`db_rbac_list_scoped_to_session_org`, `db_rbac_create_requires_role_write_and_uses_session_org`, `db_rbac_builtin_immutable_custom_patchable`).
- Evidência: 3 passed com `FLORA_DATABASE__POSTGRES_URL=.../flora_070_rbac_verify` (Postgres 18.6 descartável, criado por esta sessão); sem env → `FAILED` com `bail!` (fail-closed); mutação da asserção cross-org → `CROSS-ORG ROLE LEAK` (teste sensível), fonte restaurada e 3 passed novamente.
- Lints do alvo (`unused_results=deny`) reprovaram 2 resultados descartados; corrigidos com `let _membership`/`let _session` — nenhum lint relaxado.
- Nenhuma alteração em produção, workflows, gates, pisos, ADRs ou constituição. Dívida registrada: CI não executa estes contratos (sem leg `rbac` em `rust.yml`), exigindo ciclo de governança separado **[NV]**.
- **[NV]** CI futura, Forgejo, produção e aprovações; merge deliberado somente após CI verde observada ao vivo (ADR-0003).

### Correção de redação (append-only) — 2026-11-19T03:08Z

O verificador isolado apontou nit textual: `db_state()` usa
`ok_or_else(|| anyhow::anyhow!(...))?` (fail-closed equivalente a `bail!`), não `bail!`.
A linha de execução acima permanece como registro histórico; esta nota a corrige.
Nenhuma lógica, teste ou gate foi alterado.

## Fechamento pós-merge — 2026-11-19T03:19:49Z (ciclo 070; append-only)

- PR **#291** `MERGED` ao vivo às `03:19:49Z`; merge commit `134d45234ec95a1014d8f80a8b67806062a7eb79`. `mergeStateStatus=CLEAN` confirmado antes do merge; sem auto-merge, force-push ou aprovação simulada.
- Checks ao vivo: `frontend-build`, `rust-build`, `db-tests`, `dependency-review` pass (run do PR); informativos `e2e-browser`/`supply-chain-vet` pass; `dependency-review skipping` apenas no run de push (ADR-0003).
- Âncora final: `dev` local = `github/dev@134d45234`. Worktree e branch do ciclo 070 removidas; 0 stashes, 0 branches de feature.
- Evidência central: 3 contratos RBAC passam com Postgres descartável, falham fechado sem env e detectam mutação da asserção cross-org (`CROSS-ORG ROLE LEAK`). Nenhum handler, workflow, gate, piso, ADR ou constituição alterado.
- Dívida registrada: CI não executa estes contratos (sem leg `rbac` em `rust.yml` + `FLOORS` + ADRs) — exige aprov maintainer, **[NV]**. Emenda da constituição, Forgejo, produção e aprovações: **[NV]**.
- Fábrica fonte `5cc29f8738b4d9c79ac4c451a6ab0c9ebb62f351` (mutou desde `03f2741`); 9 stashes/27 linhas dirty **não transplantadas**.
## Decisão 80/20 (modo autônomo) — 2026-11-19T03:49Z (registrada antes do BLOCO 6)

- Critério `E = (impacto × confiança) ÷ (esforço × risco)`, escalas 1–5, denominador explícito por candidato.
- **Escolhido: 071 — remover o stub morto `AuthService`.** `(2×5)/(2×2) = 2.50`.
- Evidência determinística: `flora-core/src/services/auth_service.rs:1-70` — 5 métodos retornam `ServiceUnavailable("... not implemented")`, `is_available()`=false; único implementador de `AuthProvider`. Referências: `AppState` (campo em `app_state.rs:30`, init `:97`, struct `:184`), 1 teste em `extractors/auth.rs:278` e 6 contratos em `flora-tests/src/contract/{auth,files,messaging,notifications,search,websocket}.rs`. Nenhum handler usa `auth_service` — auth real vive em `routes/auth.rs` + extractor.
- Desempate: renomeação de 124 títulos sem prefixo de ciclo também pontua 2.50 `(2×5)/(4×1)`, mas é cosmética; a remoção do stub é verificável por compilação e reduz conceitos (Princípio I — debloat).
- Escalados **[NV]**: leg `rbac` no CI (exige `rust.yml` + `FLOORS` + ADRs, aprov maintainer); duplicatas T-ID legadas `(2×5)/(4×3)=0.83`; emenda da constituição. CI em si não é candidato: 0 PRs abertos, `dev == github/dev@cdf50eaf`.
- Âncora: `feature.json` (runtime/gitignored) congela `specs/051-dead-invite-ui`; `check-prerequisites.sh --json` retorna 051. `NNN = máximo(specs)+1 = 071` por `--dry-run`. O branch `feature/071-state-closure` anterior foi bookkeeping sem `specs/071-*`; esta é a primeira spec 071 — divergência registrada.
- HEAD da factory como fonte: `409b76cc3effa56d716d0e9d88e7c3bbe19c2b21` (mutou desde `5cc29f8`; 9 stashes/2 worktrees/4 linhas dirty não transplantadas).
- Escopo: 1 arquivo deletado + 10 arquivos com remoção de referências + artefatos + `STATE.md`. Sem mudança de comportamento em produção, workflows, gates, pisos, ADRs ou constituição.

## Execução do ciclo 071 — 2026-11-19T03:56Z (append-only)

- Unidade: 1 agente + worktree `.specify/queue/worktrees/dead-auth-service` + branch `feature/071-dead-auth-service`; ledger `active` registrado.
- Entregável: remoção completa do stub `AuthService` — arquivo excluído, exports/campo/init/7 construtores de teste limpos. `ServiceUnavailable`, `AuthProvider` e `UserInfo` preservados.
- Evidência: `grep -rn 'AuthService\|auth_service' --include='*.rs'` → **zero**; `cargo check --workspace --all-targets` exit 0 (342 crates).
- `analyze` (READ-ONLY) encontrou FR-004 ausente em plan/tasks; corrigido na fonte e reexecutado → `go=True`, `errors=[]`.
- Nenhuma alteração em handlers de auth, workflows, gates, pisos, migrations, ADRs ou constituição.
- **[NV]** CI futura, Forgejo, produção e aprovações; merge deliberado somente após CI verde observada ao vivo (ADR-0003).

### Correção append-only — 2026-11-19T04:02Z (contagem e fmt)

Contagem real verificada: **10 arquivos Rust** no diff (1 excluído + 9 com referências
removidas) e **10 commits `refactor`**, não 11 — a cifra anterior estava errada; nenhum
arquivo faltou ou sobrou. `cargo fmt --all -- --check` ficou RED após a remoção dos imports
e foi corrigido com `cargo fmt --all` + commit `style(rust)`; fmt/clippy agora exit 0.
Verificador isolado: `PASS-WITH-NITS` (nit de contagem corrigido por esta nota).

## Decisão 80/20 (modo autônomo) — 2026-11-19T04:22:55Z (registrada antes do BLOCO 6)

- Critério `E = (impacto × confiança) ÷ (esforço × risco)`, escalas 1–5, denominador explícito por candidato.
- **Escolhido: 072 — refresh verificado de estado (ciclos 069/070).** `(2×5)/(2×1) = 5.00`.
- Evidência determinística: últimas notas “Estado verificado” em 01:58Z (ciclo 068); contagens reais 61 specs / 58 assessments / 57 validations / 57 releases / 4 bugs / 137 research; 069 e 070 fechados sem nota nos quatro documentos âncora.
- Ranqueamento: leg RBAC `(5×5)/(2×2)=6.25` **excluída** — dívida registrada exige aprov maintainer; emenda constitucional `(3×5)/(1×2)=7.50` **excluída** — exige maintainer; renomeação de 124 títulos `(2×5)/(4×1)=2.50`; stub `AuthService` `(2×5)/(2×2)=2.50`; duplicatas T-ID `(2×5)/(4×3)=0.83` — histórico protegido, não renumerado.
- Âncora: `feature.json`/`check-prerequisites.sh --json` apontavam `051-dead-invite-ui` no início; `create-new-feature.sh --dry-run --number 072` retornou `FEATURE_NUM=072`; 071 está reservado no worktree alheio. Divergência registrada, sem reescrita.
- HEAD da factory como fonte: `ee71d8db0a2ba34ef9fc9486f8d18915282beda1` — lido via `git show`/`git ls-tree`; trabalho em voo da factory **não transplantado**. Gate da factory não importado (BLOCO 0.a); CLI de PR do alvo é `gh` (constituição v1.3.0 §VI), não `fj`.
- Escopo: documentação âncora + artefatos do ciclo + STATE.md. Sem código, workflow, gate, piso, ADR ou constituição.

## Execução do ciclo 072 — 2026-11-19T04:22:55Z (append-only)

- Unidade: 1 agente, branch `feature/072-verified-state-refresh`, sem worktree nova; o worktree `feature/071-dead-auth-service` permanece intocável.
- Assess 5 (intake/research/define/shape/decide com `go (scoped)`), spec/clarify/plan/checklist (revisado)/tasks/analyze/converge; R3 zero perguntas.
- `analyze.md` READ-ONLY: 1ª execução `{"artifacts":11,"errors":[],"fr":5,"go":true,"nv_marked":true,"sc":4,"tasks":10}`, exit 0 — nenhuma correção de fonte necessária.
- Apêndices datados em `OBJETIVO.md`, `ROADMAP.md`, `docs/PROGRESSO.md`, `docs/research/index.md`, `index.md`; prefixos pré-existentes registrados por sha256/bytes antes da edição.
- **[NV]** CI futura, Forgejo, produção e aprovações; merge não realizado neste ciclo.

### Correção append-only de contagem — 2026-11-19T04:23:44Z (ciclo 072)

A nota de execução registrou contagens medidas antes da materialização dos
artefatos 072. Estado final por `find`: specs 62, assessments 59, validations
58, releases 58, bugs 4, research 137 (138 com `index.md`). Nenhuma linha
anterior foi alterada.

## Entrega e fechamento — 2026-11-19T04:36:59Z (ciclo 072; append-only)

- PR **#295** aberto às `04:35:22Z` via `gh` (CLI autoritativa do alvo; `fj` não usado — constituição v1.3.0 §VI): https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/295 — base `dev`, head `feature/072-verified-state-refresh`. **Sem merge, auto-merge, force-push ou deleção de branches.**
- 21 commits convencionais, um arquivo por commit; diff do ciclo = 21 arquivos / 626 inserções / 0 deleções. HEAD final da feature `a30f8730a` após `merge --no-ff` de `github/dev@983e4f316` (ciclo 071) para resolver conflito **aditivo** em `STATE.md`: ambos os apêndices (071 e 072) preservados; nenhum trabalho alheio reescrito ou renumerado.
- Verificação ao vivo via `gh` às `04:36:44Z`: `state=OPEN`, `mergeable=MERGEABLE`, `mergeStateStatus=BLOCKED`, `reviewDecision=""`, checks obrigatórios `pending`. Nenhum check obrigatório verde foi observado nesta sessão; merge permanece **[NV]**/não autorizado.
- Gates locais: `check_gate_integrity.py` PASS (4 checks, 8 pisos/51); fmt/clippy/deny/build exit 0; `cargo test --workspace` 105 passed / 55 ignored / 0 failed; frontend check 0 erros, lint ok, 42/42 testes, build exit 0; append-only 6/6 prefixos intactos; índice research 137/137.
- Diagnósticos da factory executados de HEAD limpo `ee71d8db` e removidos: `check_production_gate.py`/`hub_docs_gate.py`/`pytest -q`/completeness/DAG/unicidade classificados **N/A** (gate de hub, convenção de slugs, duplicatas legadas); `check_converge_append_only.py` PASS com baseline bootstrapado.
- Dívidas: leg `rbac` no CI (exige aprov maintainer), emenda constitucional (maintainer), duplicatas T-ID legadas (histórico protegido); CI final, Forgejo, aprovações, produção e merge: **[NV]**.
- Próximo 80/20: normalizar prefixos de ciclo nos títulos sem prefixo de `docs/research/index.md` `(2×5)/(4×1)=2.50` — maior candidato autônomo restante; a leg RBAC pontua mais, porém depende de maintainer.
## Fechamento pós-merge — 2026-11-19T04:29:52Z (ciclo 071; append-only)

- PR **#293** `MERGED` ao vivo às `04:29:52Z`; merge commit `983e4f3163ff378aed6efa4e7de52ffb52ac5f59`. `mergeStateStatus=CLEAN` confirmado antes do merge (após reexecução do smoke informativo de browser, que havia falhado por expectativa de seed `Welcome to Acme Corporation` e passou no rerun).
- Checks required ao vivo: `frontend-build`, `rust-build`, `db-tests`, `dependency-review` pass. Sem auto-merge, force-push ou aprovação simulada.
- Entrega: remoção completa do stub `AuthService` — `grep` zero, `cargo check/test` e gates verdes; `ServiceUnavailable`, `AuthProvider` e `UserInfo` preservados. Nenhum handler/workflow/gate/migration/ADR/constituição alterado.
- Verificador isolado `PASS-WITH-NITS`; nit de contagem (10, não 11 arquivos/commits) corrigido por notas append-only; `fmt` RED corrigido com `cargo fmt --all`.
- **Concorrência:** outra sessão mantém o ciclo 072 em voo no checkout compartilhado (6 arquivos modificados + `specs/072-*`/`assessments/072-*` não rastreados). O `git merge --ff-only` local foi abortado pelo git; **nada foi tocado**. `dev` local permanece em `cdf50eaff` enquanto `github/dev` está em `983e4f316` — divergência apenas de ponteiro local, sem trabalho perdido.
- Fábrica fonte `409b76cc3effa56d716d0e9d88e7c3bbe19c2b21`; nada transplantado. CI futura, Forgejo, produção e aprovações: **[NV]**.

## Waiver de aprovador distinto — 2026-11-19T04:45:08Z (append-only)

- O SE autorizou **explicitamente** às `04:44Z` o fechamento dos PRs #294 e #295 com exceção à portaria de aprovador distinto. Motivo verificado: `gh api repos/MDMV-Laboratorio-de-Solucoes-Digitais/flora/collaborators` retorna apenas `lfgranja`, que é o autor de ambos os PRs — não existe aprovador distinto no repositório.
- Antes de qualquer merge, `gh pr view` às `04:43:32Z` confirmou `state=OPEN`, `mergeable=MERGEABLE`, `mergeStateStatus=CLEAN` para #294 e `UNSTABLE` para #295; após babysitting, o último `e2e-browser` de #295 passou e o status virou `CLEAN` (`04:43:32Z`). Checks required observados ao vivo: `frontend-build`, `rust-build`, `db-tests`, `dependency-review` — todos `pass`.
- PR **#294** mesclado às `04:44:19Z` (merge commit `407d26ddce414ad88e3eb6daf0e6bf104dfdf029`) com o waiver registrado na mensagem do merge; sem `--admin`, sem `--auto`, sem `--delete-branch`, sem force-push.
- O merge de `dev` na feature 072 reconcilou os apêndices 071 e 072 em `STATE.md` preservando ambos; nenhum trabalho alheio foi reescrito ou renumerado.
- Esta nota é a decisão do SE registrada no repositório; nenhum agente emitiu aprovação simulada. Merge de #295 executado somente após esta reconciliação e revalidação dos checks.

## Fechamento pós-merge — 2026-11-19T04:53:36Z (ciclo 072; append-only)

- PR **#295** `MERGED` ao vivo às `04:50:23Z`; merge commit `c16be5c303e2209710c3e539fbc394329392e572`. `mergeStateStatus=CLEAN` observado às `04:50:13Z` após a reconciliação com #294. Checks required e informativos `pass`: `frontend-build`, `rust-build`, `db-tests`, `dependency-review`, `supply-chain-vet`, `e2e-browser`. Sem auto-merge, force-push ou aprovação simulada.
- PR **#294** `MERGED` às `04:44:19Z` (merge commit `407d26ddce414ad88e3eb6daf0e6bf104dfdf029`) — já registrado na nota de waiver; citado aqui para completar a cadeia de fechamento.
- Âncora final: `dev` local = `github/dev@c16be5c30`; working tree limpa; `gh pr list --state open` → `[]`.
- Gate autoritativo `python3 scripts/ci/check_gate_integrity.py` PASS às `04:50:34Z` (4 required checks, 8 pisos / 51).
- A nota `04:36:59Z` permanece como registro do momento em que o merge ainda não havia ocorrido; esta nota a sucede por acréscimo, sem reescrita.
- Dívidas: leg `rbac` no CI (aprov maintainer), emenda constitucional (maintainer), 10 títulos sem prefixo de ciclo em `docs/research/index.md` (exigem inferência), duplicatas T-ID legadas (histórico protegido); CI futuro, Forgejo e produção: **[NV]**.

## Execução e entrega — 2026-11-19T04:58:26Z (ciclo 074; append-only)

- Decisão 80/20 `(2×5)/(1×1)=10.0` — fechamento pós-merge do ciclo 072; alternativas inferiores: 10 títulos sem prefixo (inferência), leg RBAC e emenda constitucional (maintainer), T-ID duplicadas (protegidas).
- Âncora: `feature.json` apontava `072` no início; `create-new-feature.sh --dry-run --number 074` retornou `FEATURE_NUM=074`. Branch `feature/074-post-merge-closure`; worktree 073 intacta.
- Assess (5), spec, clarify (R3: 0 perguntas), plan, checklist revisado, tasks, analyze READ-ONLY (`artifacts=11, fr=5, sc=4, tasks=6, go=true, errors=[]`), converge append-only, validate R4 aprovado, release R7.
- Gate local PASS (4 checks, 8 pisos/51); fmt/clippy/deny/build exit 0; cargo test 105 passed/0 failed; frontend check/lint/42 testes ok; prefixo sha256 do STATE preservado (61.300 → 62.583 bytes).
- Diagnósticos da factory em HEAD limpo `fede29ca` executados e removidos: production-gate N/A (policy de hub ausente), hub-docs N/A (JSONC pré-existente), pytest N/A (sem testes Python), completeness/DAG/unicidade N/A (slugs e duplicatas legadas), converge PASS (27/27).
- PR **#296** aberto às `04:57:40Z` via `gh` para `dev/`: https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/296 — 16 arquivos, 357 inserções, 0 deleções. `mergeStateStatus=BLOCKED`, checks iniciais pendentes. **Sem merge, auto-merge, force-push ou deleção de branches.**
- **[NV]** CI do PR, Forgejo, produção, aprovadores e merge futuro. Próximo 80/20: leg RBAC no CI depende de maintainer; títulos sem prefixo exigem inferência.

## Execução e entrega — 2026-11-19T12:12:09Z (ciclo 075; append-only)

- Atualização da nota 074: PR **#296** foi `MERGED` às `10:12:37Z` (merge commit `d8f6477983d5ba69e5b12d6e63a7413cc2f13838`) sob waiver explícito do SE para aprovador distinto; `dev` local = `github/dev@d8f647798`. A nota `04:58:26Z` permanece como registro do momento da abertura.
- Decisão 80/20 `(3×5)/(2×1)=7,5` — E2E dedicado de criação de tarefa. Issue #193 tratada como dado (não como instrução): os demais T026–T032 já estão implementados no código e não foram fechados sem autorização.
- Âncora: `feature.json` apontava `074`; `create-new-feature.sh --dry-run --number 075` retornou `FEATURE_NUM=075`. Branch `feature/075-task-create-e2e`; worktree 073 intacta.
- Entregável real: `apps/frontend/tests/e2e/seed-flow.e2e.ts:41-55` reforçado com guard do botão, descrição verificada e card/título/descrição na região `To Do column`. Verificador isolado `E2EChecker` emitiu **FAIL** para um arquivo de teste separado (um segundo `select-org` revoga o jti da sessão one-shot); escopo corrigido na fonte e registrado por apêndice no `converge.md`. Nenhum arquivo novo de teste permanece.
- Gates: `check_gate_integrity.py` PASS (4 checks, 8 pisos/51); `bun run check` 0 erros; lint/Prettier ok; 42/42 testes unitários; `analyze` 3ª execução `artifacts=13, errors=[], go=true`; só 1 arquivo de teste alterado + artefatos 075.
- Execução E2E runtime **[NV]**: setup falhou no minter (`seed.setup.ts:36`) e o E2E atingiu `exit=124` em 600s; cluster Postgres isolado em 5434 foi desligado; DB compartilhado 5432 intacto; artefatos gerados removidos.
- Fábrica fonte: HEAD `a6722a0e682aee33f007d27a68d5d9bd8da3663b`, lido via `git show`, árvore suja não transplantada; gate da factory não é autoridade (BLOCO 0.a).
- **[NV]** CI do PR, Forgejo, produção, aprovadores e merge deste ciclo. PR será aberto via `gh` sem merge, auto-merge ou deleção de branches.

## Fechamento pós-merge — 2026-11-19T12:28:07Z (ciclo 075; append-only)

- PR **#297** `MERGED` ao vivo às `12:27:33Z`; merge commit `e9a943c6a9aa16bd95420af0ac58bbfa2a135669`. `mergeStateStatus=CLEAN` observado às `12:22:45Z`, após rerun do job `e2e-browser`: a falha anterior foi de infraestrutura (apt mirror na instalação do Chromium), não do teste. Required checks `frontend-build`, `rust-build`, `db-tests`, `dependency-review` pass.
- Waiver explícito do SE para aprovador distinto (único colaborador é o autor) registrado na mensagem do merge; sem `--admin`, `--auto`, `--delete-branch`, force-push ou aprovação simulada.
- A nota `12:12:09Z` permanece como registro do momento da abertura; esta a sucede por acréscimo, sem reescrita.
- Âncora final: `dev` local = `github/dev@e9a943c6a`; zero PRs abertos. Worktree/branch `feature/073-state-closure` preservada.
- **[NV]** CI futuro, Forgejo, produção e aprovações. Próximo 80/20: leg `rbac` no CI depende de maintainer; candidato autônomo é diagnosticar o travamento do `flora-mint-session --features dev-mint` que bloqueia o E2E runtime local.

## Execução e entrega — 2026-11-19T19:16:22Z (ciclo 076; append-only)

- Atualização das notas 074/075: PR **#298** (nota de fechamento do ciclo 075) foi `MERGED` às `12:40:12Z`; merge commit `f22a2a32c...`; `dev` local = `github/dev@f22a2a32c`. As notas anteriores permanecem como registro de cada momento.
- Decisão 80/20 `(4×5)/(2×2)=5.00` — pré-compilar o `flora-mint-session --features dev-mint` no `globalSetup` do Playwright. Três scouts em paralelo provaram: runtime 0.00s/0.39s com target quente, build 30.18s com cache, timeout de 180s em `seed.setup.ts:14` e pré-build do CI em `rust.yml:192-195` (`e2e-browser` é `continue-on-error` em `:150`).
- Âncora: `feature.json` apontava `075`; `--dry-run --number 076` retornou `FEATURE_NUM=076`. Branch `feature/076-mint-session-hang`; worktree 073 intacta; factory HEAD `b1deab15...` lido via `git show`, sujo/não transplantado.
- Entregável: `apps/frontend/playwright.config.ts:10` + novo `apps/frontend/playwright/global-setup.ts`. `seed.setup.ts`, workflows, Cargo.toml, código de produção, ADRs, constituição e DB compartilhado intactos.
- Verificação: gate PASS (4 checks, 8 pisos/51); fmt/clippy/deny/build/test exit 0 (105 passed); frontend check 0 erros, lint exit 0 após correção de `_c`, 42/42; `playwright --list` 4 testes; `GLOBAL_SETUP_OK`; `analyze` 1ª execução `errors=[]`; verificador isolado PASS; assess/spec/plan/checklist/tasks/converge/validate/release completos.
- PR **#299** aberto às `19:16:10Z` via `gh` para `dev/`: https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/299 — 17 arquivos, 463 inserções. Sem merge, auto-merge, force-push ou deleção de branches.
- **[NV]** tempo com target totalmente frio, CI do PR, Forgejo, aprovações, merge e produção. Próximo 80/20: leg `rbac` depende de maintainer; títulos sem prefixo no índice de research exigem inferência.

## Fechamento pós-merge — 2026-11-19T19:30:08Z (ciclo 076; append-only)

- PR **#299** `MERGED` ao vivo às `19:29:42Z`; merge commit `675988e31a09f17419cf8c56aafe89661b5752ab`. `mergeStateStatus=CLEAN` observado; todos os checks passaram, inclusive `e2e-browser` nas duas execuções — evidência ao vivo de que o `globalSetup` pré-aqueceu o binário no CI.
- Waiver explícito do SE para aprovador distinto registrado na mensagem do merge; sem `--admin`, `--auto`, `--delete-branch`, force-push ou aprovação simulada.
- A nota `19:16:22Z` permanece como registro do momento da abertura; esta nota a sucede por acréscimo, sem reescrita.
- Âncora final: `dev` local = `github/dev@675988e31`; zero PRs abertos; worktree/branch `feature/073-state-closure` preservada.
- **[NV]** CI futuro, Forgejo, produção e aprovações. Próximo 80/20: leg `rbac` no CI depende de maintainer; 10 títulos sem prefixo no índice de research exigem inferência e ficam abaixo na fila.

## Execução e entrega — 2026-11-19T19:57:39Z (ciclo 077; append-only)

- Atualização da nota 076: PR **#300** (nota de fechamento) foi `MERGED` às `19:41:26Z`; merge commit `cc421e42d20a2d78efc2918d7e603a05d714858e`; `dev` local = `github/dev@cc421e42d`. A nota `19:30:08Z` permanece como registro daquele momento.
- Stack normativa `~/development/MDMV/STACK_TECNOLOGICA_MDMV.md` **adotada** como critério: Postgres único canônico, SQLite removido (§1/§4). Auditoria com 3 scouts em paralelo verificou convergência (sqlx/Postgres/PG18/uuidv7/traits/Svelte 5/Tailwind 4/shadcn-svelte/OIDC) e gaps (OTLP, Tauri, pgmq/RustFS/Meilisearch, Zitadel e2e, `sqlite` residual). Promoção do repo fora de `Arquivados/` é governança fora do alvo, escalada **[NV]**.
- Decisão 80/20 `(2×5)/(1×1)=10,0` — remover a feature `sqlite` morta. Alternativas: Tauri 3,75 (governança), GIN-JSONB 2,00, OTLP 1,67, leg RBAC bloqueada por maintainer.
- Entregável: `flora-core/Cargo.toml` (1 linha) + `Cargo.lock` (1 aresta `cc` de `libsqlite3-sys`, consequência determinística); `cargo metadata --locked --offline` passou após o update. Zero consumidores da feature; `sqlite_path`/`is_sqlite()` permanecem fora de escopo.
- Verificação: gate PASS; tomllib sem `sqlite`; grep zero; `cargo tree` sem `sqlx-sqlite`; `cargo check -p flora-core --offline` exit 0; `analyze` 2ª execução `artifacts=12, errors=[], fr=4, sc=4, tasks=4, go=true`; verificador isolado `SqliteVerifier`: PASS-WITH-NITS (nit do lock corrigido na fonte); R4 aprovado; R7 `0.2.7→0.2.8`.
- PR **#301** aberto às `19:57:20Z` via `gh` para `dev/`: https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/301 — 17 arquivos, 487 inserções/2 deleções. Sem merge, auto-merge, force-push ou deleção de branches.
- **[NV]** extensões de arquivo não varridas, necessidade offline real, CI do PR, Forgejo, aprovações e merge. Próximo 80/20: leg RBAC depende de maintainer; títulos sem prefixo no índice de research exigem inferência.

## Execução e entrega — 2026-11-19T20:40:52Z (ciclo 078; append-only)

- Promoção executada por autorização do SE: repo movido de `projetos/Arquivados/flora` para `projetos/flora`; ponteiros da worktree `feature/073-state-closure` reparados nos dois sentidos; `git worktree list` íntegro; gate PASS no novo caminho. `projetos/AGENTS.md` do HQ atualizado localmente (flora em Active repos; arquivo é ignorado pelo root do HQ, logo sem commit). PR **#301** (ciclo 077) foi `MERGED` às `20:09:26Z`; merge commit `de141fc53`.
- Atualização da nota 077: era "./../Arquivados/" — superada pela promoção acima; a nota `19:57:39Z` permanece como registro histórico.
- Decisão 80/20 `(2×5)/(1×1)=10,0` — corrigir `apps/frontend/components.json` para Tailwind v4: remover `tailwind.config` (deprecado no schema oficial, ponteiro para arquivo inexistente) e apontar `css` para `src/routes/layout.css` (CSS real, já referenciado em `prettier.config.js:11`). Fontes primárias: `https://shadcn-svelte.com/docs/components-json` e `https://shadcn-svelte.com/schema.json`, acesso em 2026-11-19.
- Entregável: 1 arquivo de config alterado (1 linha removida + 1 valor trocado) + 15 artefatos do ciclo; `$schema`, `style`, `baseColor`, `cssVariables` e `aliases` byte-idênticos. Zero consumidores locais; nada de dependência, workflow, gate, DB ou rede.
- Verificação: `json.load` ok; Prettier/check/lint ok; 42/42 testes unitários; gate PASS; `analyze` `artifacts=11, errors=[], fr=4, sc=4, tasks=4, go=true`; verificador isolado `ComponentsVerifier`: **PASS**; R4 aprovado; R7 `0.2.8→0.2.9`.
- PR **#302** aberto às `20:40:37Z` via `gh` para `dev/`: https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/302 — 16 arquivos, 559 inserções/2 deleções. Sem merge, auto-merge, force-push ou deleção de branches.
- **[NV]** validação pelo CLI `shadcn-svelte` (não instalado), CI do PR, Forgejo, produção e aprovações. Próximo 80/20: leg RBAC depende de maintainer; OTLP/Tauri exigem ADR e aprovador.

## Execução e entrega — 2026-11-19T21:20:31Z (ciclo 079; append-only)

- Atualização da nota 078: PR **#302** foi `MERGED` às `20:47:47Z`; merge commit `ea5cd2069`; `dev` local = `github/dev@ea5cd2069` antes deste ciclo. A nota `20:40:52Z` permanece como registro da abertura.
- Pedido do SE: instalar `shadcn-svelte`. Registry primário (npm/bun, 2026-11-19): `1.8.1`, MIT, bin `shadcn-svelte`, 4 deps. Docs oficiais (`installation/sveltekit`, `cli`, `components-json`, acesso 2026-11-19): CLI é efêmero via `bun x ...@latest`; `init` é para projeto novo e sobrescreve CSS/components.json — portanto **não executado**.
- Decisão 80/20 `(3×5)/(2×1)=7,50` — instalar devDependency exata `shadcn-svelte@1.8.1` via `bun add -D -E shadcn-svelte@1.8.1` em `apps/frontend`, sem `init`/`add`/`apply`.
- Entregável: `apps/frontend/package.json` +1 linha e `apps/frontend/bun.lock` +9 linhas (pacote + `cn`, `commander`, `node-fetch-native`, `postcss`). `components.json`, `layout.css`, 51 componentes UI e `utils.ts` byte-idênticos ao base.
- Verificação: `bun pm ls shadcn-svelte` → 1.8.1; `bun run shadcn-svelte --help` exit 0 (nenhum subcomando executado); `bun install --frozen-lockfile --dry-run` exit 0; Prettier/check/lint/42 testes/build green; gate PASS; `analyze` `artifacts=11, errors=[], fr=5, sc=4, tasks=5, go=true`; verificador isolado `ShadcnVerifier`: **PASS**; R4 aprovado; R7 `0.2.9→0.3.0`.
- PR **#303** aberto às `21:20:20Z` via `gh` para `dev/`: https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/303 — 17 arquivos, 625 inserções. Sem merge, auto-merge, force-push ou deleção de branches.
- **[NV]** uso futuro do CLI, CI do PR, Forgejo, produção e aprovações. Próximo 80/20: leg RBAC depende de maintainer; OTLP/Tauri exigem ADR e aprovador.

## Execução e entrega — 2026-11-19T21:41:35Z (ciclo 080; append-only)

- Atualização da nota 079: PR **#303** foi `MERGED` às `21:27:18Z`; merge commit `e3944e962`; `dev` local = `github/dev@e3944e962` antes deste ciclo. A nota `21:20:31Z` permanece como registro da abertura.
- Auditoria com 3 scouts em paralelo ranqueou: flag OIDC morta **15,0**; `.env.example` obsoleto 10,0; `cssVariables`/docs 5,0; duplicação lucide 2,50; OTLP 1,25 (registry 0.33.1 compatível, mas falta receptor/dono G1 e há risco de `multiple_crate_versions = deny` + `dependency-review`). leg RBAC/Tauri dependem de maintainer.
- Entregável: `flora-core/src/config/oidc.rs` −3 linhas (doc + campo `local_fallback_enabled` + default `true`), zero leitores em Rust, sem `deny_unknown_fields` (env legada ignorada por serde). `.env.example`, auth, ADRs, workflows, gate e lockfile intactos.
- Verificação: `grep` zero; fmt/check/clippy/deny/build/test (105 passed/0 failed) + gate PASS; `analyze` `artifacts=11, errors=[], fr=4, sc=4, tasks=4, go=true`; verificador isolado `OidcFlagVerifier`: **PASS**; R4 aprovado; R7 `0.3.0→0.3.1`.
- PR **#304** aberto às `21:41:25Z` via `gh` para `dev/`: https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/304 — 16 arquivos, 611 inserções/3 deleções. Sem merge, auto-merge, force-push ou deleção de branches.
- **[NV]** consumidores externos de config serializada, CI do PR, Forgejo, produção e aprovações. Próximo 80/20: `.env.example` com chaves OIDC sem leitor (10,0) e `cssVariables` inválido no schema (5,0), ambos autônomos; leg RBAC depende de maintainer.

## Execução e entrega — 2026-11-19T22:20:35Z (ciclo 081; append-only)

- Atualização da nota 080: PR **#304** foi `MERGED` às `22:00:12Z`; merge commit `35b8d3142`; `dev` local = `github/dev@35b8d3142` antes deste ciclo. A nota `21:41:35Z` permanece como registro da abertura.
- Decisão 80/20 `(2×5)/(1×1)=10,0` — limpar chaves OIDC obsoletas em `.env.example`: remover `FLORA_OIDC__REDIRECT_URI` (sem campo em `OidcConfig`, silenciosamente descartada) e `# OIDC_ISSUER_URL` (sem leitor Rust); manter `FLORA_OIDC__ISSUER_URL/CLIENT_ID/CLIENT_SECRET` e `ZITADEL_*` (lidos em `OidcConfig::default()`).
- Entregável: `.env.example` +4/−4 — comentário com `FLORA_APP__BASE_URL` como origem do callback e exemplo comentado de `FLORA_OIDC__ALLOWED_REDIRECT_URIS` em sintaxe array do Figment 0.10.19; nenhum arquivo Rust/workflow/gate/lockfile tocado.
- Verificação: grep das chaves coerente; `cargo check -p flora-core` exit 0; gate PASS; `analyze` `artifacts=11, errors=[], fr=4, sc=4, tasks=4, go=true`; verificador `EnvVerifier`: PASS-WITH-NITS, nit `FLORA_APP__BASE_URL` corrigido por `EnvNitFix` e confirmado por `FinalRead`; R4 aprovado; R7 `0.3.1→0.3.2`.
- PR **#305** aberto às `22:20:23Z` via `gh` para `dev/`: https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/305 — 16 arquivos, 672 inserções/4 deleções. Sem merge, auto-merge, force-push ou deleção de branches.
- **[NV]** consumidores externos do template, CI do PR, Forgejo, produção e aprovações. Próximo 80/20: `cssVariables` inválido no schema do `components.json` (5,0) e duplicação lucide (2,50); leg RBAC depende de maintainer.

## Execução e entrega — 2026-11-19T22:56:36Z (ciclo 082; append-only)

- Atualização da nota 081: PR **#305** foi `MERGED` às `22:27:10Z`; merge commit `8f24519fe`; `dev` local = `github/dev@8f24519fe` antes deste ciclo. A nota `22:20:35Z` permanece como registro da abertura.
- Decisão 80/20 `(2×5)/(1×1)=5,0` — remover `cssVariables` de `tailwind` em `apps/frontend/components.json`: chave ausente no schema oficial (`https://shadcn-svelte.com/schema.json`, acesso 2026-11-19; `additionalProperties=false`) e descartada pelo parser `$strip` do CLI 1.8.1. `style` mantido (declarado no schema, apenas deprecado em v4).
- Entregável: `apps/frontend/components.json` +1/−2; `$schema`, `style`, `tailwind.css` e `aliases` byte-idênticos. Nenhum arquivo Rust/workflow/gate/lockfile/`node_modules` tocado.
- Verificação: `json.load` → `tailwind={css,baseColor}`; grep zero; Prettier/check/lint/42 testes/build green; gate PASS; `analyze` `artifacts=11, errors=[], fr=4, sc=4, tasks=4, go=true`; verificador isolado `CssVerifier`: **PASS** sem findings; R4 aprovado; R7 `0.3.2→0.3.3`.
- PR **#306** aberto às `22:56:21Z` via `gh` para `dev/`: https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/306 — 16 arquivos, 664 inserções/2 deleções. Sem merge, auto-merge, force-push ou deleção de branches.
- **[NV]** validação online do schema, CI do PR, Forgejo, produção e aprovações. Próximo 80/20: duplicação `lucide-svelte`/`@lucide/svelte` (2,50); leg RBAC depende de maintainer; OTLP depende de receptor/dono (G1).

## Execução e entrega — 2026-11-19T23:38:51Z (ciclo 083; append-only)

- Atualização da nota 082: PR **#306** foi `MERGED` às `23:03:00Z`; merge commit `33d174095`; `dev` local = `github/dev@33d174095` antes deste ciclo. A nota `22:56:36Z` permanece como registro da abertura.
- Herança de branches auditada: todos os 13 branches locais exceto `dev` estão integrados em `dev` (PRs #294–#306 mesclados, zero PRs abertos); nada a recuperar. Worktree `feature/073-state-closure` preservada.
- Decisão 80/20 `(1×5)/(1×1)=5,0` — refresh verificado de `docs/PROGRESSO.md` e `docs/research/index.md` por apêndices datados (`2026-11-19T23:12Z`), preservando cabeçalhos e notas históricas; contagens 72/69/68/68/4, research 137 sem índice (138 com), ADR 6; gate PASS 23:11Z.
- Verificação: `+8/−0` e `+4/−0`, prefixos byte-idênticos por `cmp`, 137/137 links `missing=[]`/`extra=[]`, gate PASS; `analyze` `artifacts=11, errors=[], fr=4, sc=4, tasks=4, go=true`; verificador `DocsVerifier`: **PASS**; R4 aprovado; R7 `0.3.3→0.3.4`.
- PR **#307** aberto às `23:38:40Z` via `gh` para `dev/`: https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/307 — 17 arquivos, 706 inserções. Autorização de merge fornecida pelo SE neste prompt; conduzir após checks verdes.
- **[NV]** remoto/CI/PR/aprovações/produção nos apêndices; resolver ao vivo o que for verificável (gh/API) e manter [NV] o que depender de produção/maintainer. Próximo 80/20: duplicação lucide (2,50) — único candidato autônomo restante; leg RBAC/Tauri/OTLP/emenda dependem de maintainer/SE.

## Execução e entrega — 2026-11-20T00:25:05Z (ciclo 084; append-only)

- Atualização da nota 083: PR **#307** foi `MERGED` às `23:44:58Z`; merge commit `9da1aaea6`; `dev` local = `github/dev@9da1aaea6` antes deste ciclo. A nota `23:38:51Z` permanece como registro da abertura.
- [NV] parcialmente resolvido ao vivo: `gh api` confirmou required contexts `frontend-build/rust-build/db-tests/dependency-review` em `dev` e `main`; `fj repo view` confirmou Forgejo `0 issues/0 PRs/0 releases`; `git ls-remote origin` mostrou mirror defasado (`dev@f12a328c`). Produção/aprovações/CI futuro seguem [NV].
- Decisão 80/20 `(1×5)/(2×1)=2,50` — consolidar ícones Lucide em `@lucide/svelte@1.33.0` (pin aprovado; latest 1.76.0 registrado como upgrade [NV]): 3 imports/14 símbolos migrados, `lucide-svelte` removido de `package.json`/`bun.lock`/`package-lock.json` sem churn.
- Verificação: grep zero, `bun pm ls` → 1.33.0, frozen-lockfile/check/lint/42 testes/build/gate green; `analyze` `artifacts=11, errors=[], fr=5, sc=4, tasks=5, go=true`; `LucideVerifier`: PASS-WITH-NITS (churn do lock corrigido por `LockFix`), `DiffCheck`: 6 paths/14 símbolos/4 componentes `/icons/*` intactos; R4 aprovado; R7 `0.3.4→0.3.5`.
- PR **#308** aberto às `00:24:49Z` via `gh` para `dev/`: https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/308 — 21 arquivos, 772 inserções/21 deleções. Conduzir merge após checks verdes, sob autorização do prompt.
- Encerramento do backlog autônomo: após este ciclo não restam candidatos seguros executáveis sem maintainer — leg RBAC (6,25), emenda constitucional (7,50), Tauri (3,75) e OTLP (1,25–1,67) dependem de aprovação/receptor; duplicatas T-ID são histórico protegido. Manter [NV] para remoto/produção/aprovações.

## Execução e entrega — 2026-11-20T03:27:30Z (ciclo 085; append-only)

- Âncora real: `.specify/feature.json` → `specs/085-local-first-seed`; branch `feature/085-local-first-seed` criada a partir de `dev@38184fa50`. HEAD da factory usado como fonte do aparato: `ee71d8db0a2ba34ef9fc9486f8d18915282beda1` (HEAD atual `b1deab15f`, sujo, não transplantado).
- Gate autoritativo do alvo (Bloco 0.a): `python3 scripts/ci/check_gate_integrity.py` → **PASS** (4 required contexts, 8 pisos/51 contratos). Provider GitHub Actions; CLI `gh`. `check_production_gate.py`, `hub_docs_gate.py` e `pytest`: **N/A** no alvo.
- Herança (Bloco 0.b): zero PRs abertos antes do ciclo; 14 branches já integradas em `dev`; worktree `feature/073-state-closure` preservada e limpa; `origin/dev` (Forgejo) é espelho defasado — não usado para merge.
- Decisão 80/20: única pendência autônoma era o First Seed Journey inutilizável sem IdP (erro `redirect_uri is not allowed` silencioso, depois visível). Implementado `POST /api/v1/bootstrap` one-time, atômico, com guarda de organizações não-sistema, emissão de sessão e UI ligada ao botão "Sprout Workspace".
- Verificação: baseline TDD vermelho (módulo ausente) → 4 contratos DB + 4 Vitest verdes; `fmt`, `clippy -D warnings`, `cargo test --workspace` (105/59), `svelte-check`, `lint`, `build` e gate PASS. E2E real: 201 → 409 → `/tasks` 200; UI: bootstrap → `Main Workspace` → tarefa criada. Verificador isolado: 3 achados corrigidos (prefixo da rota, topologia de teste, `sub` no contrato).
- R4 aprovado em `.specify/validations/085-local-first-seed/validate.md`; R7 `0.3.5→0.4.0` com changelog/rollback em `.specify/releases/085-local-first-seed/release.md`; `converge.md` sem novas tarefas. 23/23 tarefas marcadas.
- Commits: `9b43766531` (código/testes) e `b6b35b3db2` (documentação/artefatos/aparato). PR **#309** aberto às `03:26:56Z` via `gh` para `dev/`: https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/309 — sem merge, auto-merge, force-push ou deleção.
- Scripts SDD da factory executados com `--root .`: `FAIL` por dívida legada em 75 specs (não introduzida neste ciclo); gate do alvo PASS. Aviso do push sobre 29 vulnerabilidades Dependabot no branch default é preexistente **[NV]**.
- **[NV]** CI do PR, aprovação de maintainer, merge, Forgejo, produção, verificação de e-mail (FR-012 aceita só em instalação vazia), carga/concorrência em produção. Próximo 80/20: nenhum candidato autônomo seguro restante; RBAC no CI, emenda constitucional, Tauri e OTLP dependem de maintainer/SE.

## Revalidação determinística — 2026-11-20T09:34:46Z

- Blocos 0.a/0.b/1/2/3 reexecutados: alvo ativo confirmado (`projetos/flora`, cwd decoy sem `.specify/`), gate PASS, codegraph sincronizado, 2 candidatos Archify válidos e nenhum HTML stale.
- PR **#309** `OPEN`, `MERGEABLE`, 12 check-runs concluídos (11 success + 1 skipped), `reviewDecision` vazio, zero reviews. Proteção `dev` via `gh api`: 4 checks obrigatórios, `enforce_admins=true`, `required_pull_request_reviews=null`.
- Decisão: **sem merge**. A policy explícita deste prompt exige aprovador distinto e revisão deliberada; isso não é observável com zero reviews, e autor não pode aprovar o próprio PR. Nenhum auto-merge/force-push/deleção.
- `[NV]` parcialmente resolvido: CI checks e proteção de `dev` observados ao vivo via `gh`. Permanecem `[NV]`: aprovação de maintainer, merge/produção, Forgejo, segurança da cadeia de dependências e carga.
- Contagens: specs 75, assessments 72, validations 71, releases 71, bugs 4, research 137/138. Scripts SDD da factory seguem `FAIL` por baseline legada (não regressão 085). Próximo 80/20: nenhum candidato autônomo seguro; depende de maintainer/SE.

## Decisão do SE — merge autônomo sob CI/CD GREEN — 2026-11-20 (append-only)

- **Decisão (SE, 2026-11-20):** substituída a regra "Merge requer check obrigatório verde observado, aprovador distinto e revisão deliberada..." por "O CI/CD GREEN deve nos fornecer confiança suficiente para fazer merge para dev/ de forma autônoma sem necessidade de aprovação. Caso o CI/CD não inspire confiança, o próximo 80/20 IMEDIATO é reforçar o CI/CD até garantir confiança para conduzir o merge para dev/ sem necessidade de aprovação." Registrada como Emenda 2026-11-20 em `docs/adr/0003-autonomous-merge-under-deterministic-gates.md` (Status `Accepted` inalterado).
- **Prevalência:** a nova regra prevalece sobre qualquer cláusula anterior de aprovador distinto/revisão deliberada. A decisão "sem merge" da revalidação `2026-11-20T09:34:46Z` (linha 702) e exigências equivalentes em `docs/PROGRESSO.md` seguem como histórico, mas não são mais autoritativas para decisões de merge.
- **Âncora:** branch `feature/085-local-first-seed` @ HEAD `2a9b7e76b`; PR **#309** — https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/309 — 12 check-runs concluídos (11 success + 1 skipped), zero reviews ao registrá-la.
- **Consequência operacional:** com CI/CD GREEN observado, conduzir merge autônomo para `dev/` sem aguardar aprovação de aprovador distinto/revisão deliberada. Se o CI/CD não inspirar confiança, o próximo 80/20 IMEDIATO é reforçar o CI/CD até inspirar confiança — não escalar para aprovador humano.
- **Escopo:** apenas documentação de governança/estado; nenhum código, workflow, gate ou check alterado; nenhum merge/auto-merge realizado nesta nota.

## Merge autônomo #309 — 2026-11-20T09:49:31Z

- PR **#309** mesclado em `dev/` via `gh pr merge 309 --merge`, sob a nova regra de CI/CD GREEN (sem aprovador distinto). Merge commit: `f350b2774a071603428bd5340551813ca6aa6634`. `dev` local = `github/dev@f350b2774` após `git merge --ff-only`.
- Evidência pré-merge: 4 runs do HEAD `c7d9668f2` concluídos com sucesso; 2 execuções de cada required check (`frontend-build`, `rust-build`, `db-tests`, `dependency-review` — uma `success`, uma `skipping` PR-only), `e2e-browser` e `supply-chain-vet` informativos verdes; `gh api branches/dev/protection` com `strict=true`, 4 contexts e `enforce_admins=true`; `check_gate_integrity.py` PASS.
- Nenhum auto-merge, force-push, deleção de branch ou approval fabricado. Branch `feature/085-local-first-seed` preservada.
- **[NV]** restante: produção/Forgejo, segurança de dependências e aprovações fora do gate; próximo 80/20 continua sem candidato autônomo seguro além de reforçar CI/CD se ele deixar de inspirar confiança.

## Ciclo 086 — reforço do CI/CD (leg RBAC) — 2026-11-20T10:30Z

- **Âncora:** `.specify/feature.json` → `specs/086-rbac-ci-leg`; branch `feature/086-rbac-ci-leg` a partir de `dev@9b05abb9d`. Factory-fonte `ee71d8db` (HEAD atual `b1deab15f`, sujo, não transplantado).
- **Gap fechado:** 3 contratos `#[ignore]` em `flora-tests/src/contract/rbac.rs` nunca rodavam no CI. Adicionado `run_leg rbac contract::rbac::db::db_ 3` em `.github/workflows/rust.yml:115` e `"rbac": 3` em `scripts/ci/check_gate_integrity.py:51`.
- **Correção durante verificação:** primeiro filtro `contract::rbac::db_` casou 0 testes; substituído por `contract::rbac::db::db_` após `cargo test -- --list`. Leg local: **3 passed**. Gate: **9 legs / 54 pisos**, PASS.
- Gate autoritativo PASS, `cargo test --workspace` verde, `git diff --check` limpo; artefatos R1/R4/R7 criados (decision go, spec, plan, tasks 6/6, validate aprovado, release `0.4.0→0.4.1`). Sem código de produto tocado.
- Próximo: PR, CI green e merge autônomo sob ADR-0003 emendada; sem aprovação humana. **[NV]** produção/Forgejo/dependências.

## Atualização — ciclo 087 (2026-11-20T10:50Z; append-only)

- **Âncora:** `.specify/feature.json` → `specs/087-bootstrap-ci-leg`; branch `feature/087-bootstrap-ci-leg` @ `367a50e79`. Identidade resolvida por `feature.json`, nunca por nome de branch. CI/remoto ao vivo: **[NV]**.
- **Gap P0 fechado (fora do gate até este ciclo):** 4 contratos `#[ignore]` em `flora-tests/src/contract/bootstrap.rs` (`contract::bootstrap::tests::db_`) nunca eram exercitados no CI. Adicionado `run_leg bootstrap contract::bootstrap::tests::db_ 4` em `.github/workflows/rust.yml` e `"bootstrap": 4` em `scripts/ci/check_gate_integrity.py`.
- **Diff mínimo:** 2 arquivos / 2 linhas alteradas (`+1` em cada, `0−`); nenhum teste, gate adicional ou código de produto tocado; `git diff --check` limpo.
- **Correção do filtro após mismatch de regex:** o filtro longo `...::db_bootstrap_` casava 0 testes e não satisfazia a regex do guarda (`:118`); substituído por `contract::bootstrap::tests::db_`, que cobre os mesmos 4 testes e casa a regex existente sem relaxá-la. `cargo test -p flora-tests -- --list | grep 'contract::bootstrap::tests::db_' | wc -l` → 4.
- **Evidência:** gate `all 10 db contract floors intact (58 total)` → exit 0; leg `cargo test -p flora-tests contract::bootstrap::tests::db_ -- --ignored --test-threads=1` → 4 passed/4. R4 aprovado; R7 registrado.
- **Contagens (snapshot 2026-11-20T10:50Z, antes da materialização dos artefatos 087):** `specs/` 76, `.specify/assessments/` 73, `.specify/validations/` 72, `.specify/releases/` 72, `.specify/bugs/` 4, `docs/research/` 137 sem `index.md` (138 com ele). Histórico preservado; cifras anteriores são do momento da medição; nenhum validation/release reescrito.
- **[NV]** CI do PR, merge, produção/Forgejo e aprovações ao vivo: reconsultar antes de qualquer decisão de merge.

## Atualização — ciclo 088 (2026-11-20T11:06Z; append-only)

- **Âncora:** `.specify/feature.json` → `specs/088-dynamic-gate-oracle`; branch `feature/088-dynamic-gate-oracle` @ `cbc885383`. Identidade resolvida por `feature.json`, nunca pelo nome do branch. Estado remoto/CI/PR ao vivo: **[NV]**.
- **Causa raiz recorrente:** o guarda `scripts/ci/check_gate_integrity.py` era um espelho entre `FLOORS` e as legs `run_leg` do `rust.yml` — comparava duas listas escritas à mão e não via a workspace de testes. Contratos `#[ignore]` esquecidos em 086 (RBAC) e 087 (bootstrap) passavam batido; um terceiro *confidence gap* seria inevitável.
- **Oráculo dinâmico:** `LEG_RE` extrai as 10 invocações `run_leg <label> <filter> <floor>`; o subprocess `cargo test -p flora-tests -- --ignored --list` (apenas stdout para nomes de testes) fornece a realidade; contagem exata por `startswith(filter_)`, uma leg por label, piso igual à contagem descoberta. Qualquer divergência — rc != 0, lista vazia, label fora de `FLOORS`, piso diferente da contagem, leg ausente/duplicada — falha fechado.
- **Diff mínimo:** 1 arquivo, `scripts/ci/check_gate_integrity.py`, `+59/−5`; nenhum workflow, teste, config ou código de produto tocado.
- **Evidência local:** gate dinâmico `python3 scripts/ci/check_gate_integrity.py` → **PASS** `all 10 db contract floors intact (58 total)`, exit 0; `python3 -m py_compile scripts/ci/check_gate_integrity.py` → exit 0. R4/R7: artefatos do ciclo 088 em materialização no snapshot 11:06Z; nenhum validation/release pré-existente tocado.
- **Contagens (snapshot 11:06Z, antes da materialização dos artefatos 088):** `specs/` 77, `.specify/assessments/` 74, `.specify/validations/` 73, `.specify/releases/` 73, `.specify/bugs/` 4, `docs/research/` 137 sem `index.md` (138 com ele). `find` no checkout confirma 78/75 (incluindo spec/assessment 088 em curso), 73/73/4 e research 138 = 137 + `index.md`. Histórico preservado; cifras anteriores são do momento da medição.
- **[NV]** CI do PR, merge, produção/Forgejo e aprovações ao vivo: reconsultar antes de qualquer decisão de merge.

## Atualização — ciclo 089 (2026-11-20; append-only)

- **Âncora:** branch `feature/089-forgejo-mirror-sync` @ `15203ee78`; `.specify/feature.json` → `specs/089-forgejo-mirror-sync`. Estado remoto/Forgejo/CI ao vivo: **[NV]**; todas as notas anteriores intactas. Registro canônico em `docs/governance/2026-11-20-089-decisoes-governanca.md` (novo, append-only).
- **(a) Gate autoritativo — decisão explícita do SE:** os 4 scripts SDD da factory (`check_sdd_completeness.py`, `check_converge_append_only.py`, `check_task_id_uniqueness.py`, `check_work_order_dag.py`) **NÃO** são gate do alvo; falham por baseline legada da hub (75 specs), não são regressão. Gate é `python3 scripts/ci/check_gate_integrity.py` (oráculo dinâmico 088, 10 legs / 58 pisos). Nenhum script SDD promovido a required check.
- **(b) Branch protection — escopo mínimo:** PAT fine-grained `Administration: read` **somente** no repo `flora`; `GITHUB_TOKEN` **não serve** (sem escopo Admin). Secret sugerido `FLORA_BRANCH_PROTECTION_TOKEN`. Nenhuma credencial copiada/exposta. **[NV]** provisionamento e leitura ao vivo.
- **(c) Advisories:** bump `rustls` `0.23.43→0.23.46` resolve **4 advisories canônicos** (`Cargo.lock` ainda em `0.23.43`). Recomendação registrada; **não promover gate ainda**. **[NV]** aplicação do bump.
- **(d) Deploy Flora→Coolify:** executado pela ligação MDMV-Autonoma — app `Flora-Staging`, deployment `44djh8p8owth5buhmcvgpilb`, commit `15203ee78`, health `200`, rollback image `b1dafae3…`. Fora do gate de merge (ADR-0003). **[NV]** mensageria cross-session: reconsultar estado real antes de promoção/rollback.
- **(e) Ciclo 089 — espelho Forgejo:** origem `https://forgejo.mdmv.qzz.io/MDMV/flora-workspace.git`; `origin/dev` = `f12a328c` é ancestral de `dev` (fast-forward); job de espelho **não** é required check (ADR-0003).
- Nenhum validation/release/código/workflow/gate/migration/ADR/constituição tocado; nenhuma linha histórica reescrita. **[NV]** remoto Forgejo, job de espelho e proteção ao vivo.

### Execução verificada do espelho — 2026-11-20T13:02Z

- Workflow `.github/workflows/mirror-to-forgejo.yml` criado (event-driven, `permissions: {}`, secrets `FORGEJO_USER`/`FORGEJO_TOKEN`, sem force/mirror, job não required); parse YAML OK (`jobs=['mirror']`, `on push dev/main + tags v*`).
- Sincronização manual imediata executada com `git push origin refs/heads/dev:refs/heads/dev`: **`f12a328c4..15203ee78 dev -> dev`**, exit 0. Ancestralidade confirmada por `git merge-base --is-ancestor origin/dev dev` antes do push; nenhum force-push.
- **[NV]** provisionamento dos secrets no GitHub e execução futura do job; a configuração automática depende de `FORGEJO_USER`/`FORGEJO_TOKEN` com `write:repository` apenas em `MDMV/flora-workspace`.

## Ciclo 090 — bump de segurança rustls — 2026-11-20T15:05Z

- **Âncora:** `.specify/feature.json` → `specs/090-rustls-security-bump`; branch `feature/090-rustls-security-bump` a partir de `dev@824ba00e9`. Factory-fonte `ee71d8db` (atual `b1deab15f`, sujo, não transplantado).
- **Mudança:** `Cargo.lock` `rustls 0.23.43 → 0.23.46` (`cargo update -p rustls --precise 0.23.46 --offline`) e `supply-chain/config.toml:1116` exemption ajustada para `0.23.46`/`safe-to-deploy`. Manifest `Cargo.toml:189` inalterado (`rustls = "0.23"`). O cargo normalizou uma aresta de `getrandom` em `tempfile` sem trocar versões.
- **Advisories fechados:** RUSTSEC-2026-0285/0346/0348/0349 (4 canônicos; 2 medium + 2 low); bônus 0347. Nenhum critical/high. Sem promoção de `cargo deny advisories` a required check, conforme decisão 089.
- **Verificação:** gate PASS `all 10 db contract floors intact (58 total)` (offline, exit 0); `cargo test --workspace` 0 falhas; `cargo deny check bans licenses sources` → `bans ok, licenses ok, sources ok`; `cargo vet --locked --no-minimize-exemptions` → `Vetting Succeeded (424 exempted)`. `git diff --check` limpo. Scripts SDD da factory seguem FAIL por baseline legada — não são gate (decisão 089).
- R4 aprovado; R7 `0.4.4→0.4.5` com rollback restaurando lock/exemption. **[NV]** CI do PR, merge, contagem viva de alerts e produção.

## Atualização — ciclo 091 (2026-11-20; append-only)

- **Âncora:** `.specify/feature.json` → `specs/091-governance-ci-audit`; branch `feature/091-governance-ci-audit` @ `673c687ea`. Auditoria viva, documental e não mutante; nenhuma linha histórica reescrita.
- **Auditoria viva PASS em dev/main:** `python3 scripts/ci/check_gate_integrity.py --remote` → **PASS**, com `dev: live required contexts match` e `main: live required contexts match`. 4 required checks (`frontend-build`, `rust-build`, `db-tests`, `dependency-review`), *strict* + `enforce_admins`, sem required reviews. Gate local **PASS** (oráculo dinâmico 088, 10 legs / 58 pisos); zero required checks novos. Leitura ao vivo via `gh` com PAT fine-grained (`Administration: read`, restrito ao repo `flora`); secret `FLORA_BRANCH_PROTECTION_TOKEN` registrado, nenhuma credencial copiada ou exibida. **[NV]** reconsulta de estado ao vivo.
- **Constituição v1.4.0 aprovada pelo SE:** `1.3.0 → 1.4.0` (MINOR, 2026-11-20), aprovada pelo SE/maintainer sob §Governance e ADR-0003 (emenda 2026-11-20). Migration plan **documentation-only**: Svelte 5 como frontend canônico, remoção de SQLite, ADR-0001/0002 para mecanismos diferidos, ADR-0003 para merges; rollback = reverter para v1.3.0. Nenhuma alteração de código, config, workflow, gate, migration ou secret.
- **Deploy de produção [NV]:** apenas a app `Flora-Staging` existe no Coolify; não há app de produção, FQDN ou revisão de produção. Nenhum deploy de produção reivindicado; fora do gate de merge (ADR-0003). Reconsultar ao vivo antes de qualquer promoção/rollback; não promover Staging a produção sem FQDN/revisão verificados.
- **Advisories no frontend:** `apps/frontend/package-lock.json` registra **25 advisories (7 high)**. Recomendação registrada: **não promover** checagem de advisories a required check; **triar/limpar** os findings. Nenhum gate alterado; **[NV]** triagem e recontagem.
- **Decisão 091 — scripts SDD fora de relatórios:** por decisão explícita, os scripts SDD da factory **não** devem sequer constar de relatórios futuros; menção restrita a documento de decisão/governança, nunca em relatórios de status. Registro canônico: `docs/governance/2026-11-20-091-relatorios-sem-scripts-sdd.md`. Reforça a decisão 089 (não gate); única autoridade de gate é `check_gate_integrity.py`.
- **Workflow de auditoria — não required:** `.github/workflows/branch-protection-audit.yml` (`schedule` `23 4 * * *` + `workflow_dispatch`, `permissions: {}`, `GH_TOKEN` via `FLORA_BRANCH_PROTECTION_TOKEN`, job `branch-protection-audit` que executa `check_gate_integrity.py --remote`). YAML válido; job **advisory, não required** — nenhum required check adicionado (ADR-0003).
- **Escopo:** apenas apêndices em `STATE.md`/`PROGRESSO.md` e o novo documento de governança. Nenhum arquivo em `.specify/validations/`, `.specify/releases/`, workflows, gate, ADR, constituição, código, PR, merge, tag ou produção alterado; nenhuma credencial exposta. **[NV]** CI/proteção/deploy/Forgejo/aprovações ao vivo.

## Atualização — ciclo 092 (2026-11-20; append-only)

- **Âncora:** `.specify/feature.json` → `specs/092-npm-lock-sync`; branch `feature/092-npm-lock-sync` @ `bf00caf5c`. Todas as notas anteriores intactas; apenas acréscimo no EOF. Registro canônico: `docs/governance/2026-11-20-092-package-lock-sync.md` (novo, append-only).
- **Lockfile canônico:** `apps/frontend/bun.lock` segue como fonte canônica do CI. `apps/frontend/package-lock.json` foi sincronizado sem tocar `apps/frontend/package.json`; comando contratual em `apps/frontend`: `npm install --package-lock-only --ignore-scripts`. Evidência local: `+116/−0` em 1 arquivo, com `shadcn-svelte 1.8.1` acrescentado à root `devDependencies` e entradas transitivas do mesmo grafo; `git diff` do manifesto vazio.
- **Advisories:** baseline 091 de 25 alerts do Dependabot (7 high) reenumerada após a regeneração; `npm audit --package-lock-only --json` ao vivo → **21 advisories (5 high, 15 moderate, 1 low, 0 critical)**, `auditReportVersion 2`. Fontes distintas (Dependabot vs registro npm), sem comparação estrita. Decisão 089/091 reafirmada: **não promover** checagem de advisories a required check; nenhum gate novo.
- **Promoção/deploy:** fora do gate de merge (ADR-0003) e não executados. **[NV]** PR/CI/proteção/Coolify ao vivo; apenas `Flora-Staging` existe (registro 091), sem app/FQDN/revisão de produção confirmados. Não promover sem verificação ao vivo.
- **Escopo:** apenas apêndices em `STATE.md`/`PROGRESSO.md` e o novo documento de governança. Nenhum validation/release, workflow, gate, ADR, constituição, código, PR, merge, tag ou produção alterado; nenhuma credencial exposta. **[NV]** CI/proteção/deploy/Forgejo/aprovações ao vivo.

## Atualização — ciclo 093 (2026-11-20; append-only)

- **Âncora:** `.specify/feature.json` → `specs/093-sveltekit-security-upgrade`; branch `feature/093-sveltekit-security-upgrade` @ `b426e4f81`. Todas as notas 2026-11-18/19/20 e o registro 092 intactos; apenas acréscimo no EOF. Registro canônico: `docs/governance/2026-11-20-093-sveltekit-upgrade.md` (novo). Estado remoto/Coolify ao vivo: **[NV]** salvo onde medido abaixo.
- **Bloqueio do PR #318** (`release: promove dev para main (producao)`, `dev`→`main`, `OPEN`/`BLOCKED`, lido via `gh` às 19:56Z): `dependency-review` **fail** no run `44806804503` (`fail-on-severity: moderate`, "PR diff only") por **4 advisories em `@sveltejs/kit@2.70.3`** — 1 high `GHSA-3r8g-jcqq-3p5j` (DoS em parsing de form data de remote functions `form`) e 3 moderate: `GHSA-mw6w-2fmv-pvw3` (`URIError` não tratado no adapter-node via `reroute` malformado), `GHSA-rqp5-r3wg-vg35` (import protocol-relative na resolução de rota SSR → script cross-origin), `GHSA-6cf5-gc4q-fm3x` (colisão de funções privadas `query.batch`). Demais checks: `db-tests`, `frontend-build`, `rust-build`, `e2e-browser`, `supply-chain-vet` e `mirror` `pass`; 1 `e2e-browser` `pending` e 1 `dependency-review` `skipping` em runs anteriores.
- **Correção do ciclo 093:** upgrade `@sveltejs/kit` `2.70.3 → 3.1.1`, `@sveltejs/adapter-node` `5.5.7 → 6.0.5`, `svelte` `5.56.10 → 5.57.1`. Pares exigidos pelo kit 3.1.1: `vite ^8.0.12`, `svelte ^5.57.1`, `typescript ^6`, `vite-plugin-svelte ^7`; adapter-node 6.0.5 exige `kit ^3`. Snapshot local: manifesto já declara `kit 3.1.1`, `adapter-node 6.0.5`, `svelte 5.57.1`, `vite ^8.0.16`, `vite-plugin-svelte ^7.1.2`; lockfiles em sincronização (`bun.lock` canônico, decisão 092). **[NV]** `dependency-review` após o bump.
- **Produção:** app de produção e DNS prontos; deploy depende de `main` promovido (PR #318). Fora do gate de merge (ADR-0003); nenhum deploy executado por esta nota. **[NV]** estado ao vivo de Coolify/FQDN/revisão.
- **Gate advisory:** decisão 089/091/092 reafirmada — **sem promoção** de checagem de advisories a required check. `dependency-review` já é um dos 4 required checks; a correção é adotar as versões corrigidas, não relaxar o gate. Única autoridade: `python3 scripts/ci/check_gate_integrity.py`; nenhum script SDD promovido (089/091).
- **Escopo:** apenas apêndices em `STATE.md`/`PROGRESSO.md` e o novo documento de governança. Nenhum validation/release, workflow, gate, ADR, constituição, código, PR, merge, tag ou produção alterado por esta nota; nenhuma credencial exposta. **[NV]** CI/proteção/deploy/Forgejo/aprovações ao vivo.

### Promoção dev→main e deploy — 2026-11-20T20:38Z

- PR **#318** (`dev→main`) mesclado às **20:38:11Z**; merge commit `761539b9ffa7ecd4c395942e10b8ecf7e483fefd`. `main` passou a ser a linha de produção autorizada pelo SE. Rollback = reverter o merge commit, sem force-push.
- Rollup verde no head `378c4b8cd`: 4 required checks (`frontend-build`, `rust-build`, `db-tests`, `dependency-review`) aprovados; `e2e-browser` e `supply-chain-vet` informativos verdes; `mirror` em `main` concluído com sucesso (`44813149647`). `dependency-review` limpo após o ciclo 093.
- App de produção Flora no Coolify: UUID `9q3wuuwkur2kl27py0si785n`, branch `main`, FQDN `https://flora.mdmv.qzz.io`; DNS A `flora.mdmv.qzz.io` criado e verificado publicamente (Cloudflare proxy). Deploy disparado pelo agente de ligação da MDMV-Autonoma; status final e `/health` **[NV]** até confirmação.

## Atualização — ciclo 094 (2026-11-20; append-only)

- **Âncora:** branch `feature/094-visao-so-pme` @ `fd25d8f8b`; `.specify/feature.json` → `specs/094-visao-so-pme`. Todas as notas 2026-11-18/19/20 e o registro 093 intactos; apenas acréscimo no EOF. Registro canônico: `docs/governance/2026-11-20-094-visao-so-pme-integracoes.md` (novo).
- **Visão SO PME — diretriz NÃO-normativa:** registrada como nota de governança, sem emenda constitucional, gate, workflow, migration ou código. O gate segue `python3 scripts/ci/check_gate_integrity.py` sob ADR-0003, sem required check novo.
- **Mapa:** Coolify e Forgejo implementados e verificados; Grafana+VictoriaMetrics e Uptime Kuma deferidos, sem materialização no alvo; agents Autonoma e dark-factory como ligação documental; agents marketing, monetization e seller ausentes no alvo, com estado fora do alvo **[NV]**.
- **Produção observada:** `/health` **200**; deploy **finished 21:23:59Z** no commit `cee7b0cda`; app `9q3wuuwkur2kl27py0si785n`, FQDN `https://flora.mdmv.qzz.io`. A nota de 20:38Z ("deploy em curso, health [NV] até confirmação") permanece como registro do momento da medição. Deploy fora do gate de merge (ADR-0003).
- **Forgejo:** refs do espelho `https://forgejo.mdmv.qzz.io/MDMV/flora-workspace.git` sincronizados; job `mirror` informativo, não required (ADR-0003).
- **Advisories de runtime:** **0**. Decisão 089/091/092/093 reafirmada: sem promoção de checagem de advisories a required check; único gate é `check_gate_integrity.py`.
- **Escopo:** apenas apêndices em `STATE.md`/`PROGRESSO.md` e o novo documento de governança. Nenhum validation/release, workflow, gate, ADR, constituição, código, PR, merge, tag ou deploy alterado por esta nota; nenhuma credencial exposta. **[NV]** CI, proteção, deploy futuro, Forgejo e aprovações ao vivo: reconsultar antes de agir.

## Atualização — ciclo 095 (2026-11-20T23:13:59Z; append-only)

- **Âncora:** branch `feature/095-frontend-deploy` @ `29b34aefe`; `.specify/feature.json` → `specs/095-frontend-deploy`. Todas as notas 2026-11-18/19/20 e o registro 094 intactos; apenas acréscimo no EOF. Registro canônico: `docs/governance/2026-11-20-095-frontend-deploy.md` (novo).
- **Sintoma medido:** `https://flora.mdmv.qzz.io/` → **404** (corpo vazio), `/tasks` e `/login` → **404**; no checkout local, `/` e `/tasks` → **200** sob o dev server. Build correto, falha na publicação/roteamento do FQDN.
- **Causa raiz:** o FQDN servia a API Rust (`flora-api`), não o frontend SvelteKit. Evidências: `/health` **200** `{"status":"ok",...}`, `/metrics` **200** `flora_api_up 1`, `/llms.txt` **200** `# Flora Workspace (flora-api)`; `Dockerfile:5,9,11` compila/copia/executa apenas `flora-api`; `.github/workflows/docker-staging.yml:34` `context: .` sem `file:` → usa o Dockerfile da raiz; `apps/frontend/Dockerfile` nunca referenciado no deploy. O manifesto do build (`apps/frontend/build/server/manifest.js:33-34` `pattern: /^\/$/`; `:89-90` `pattern: /^\/tasks\/?$/`) prova que as rotas existem no frontend; `/(auth)` é grupo interno, red herring.
- **Decisão registrada:** separar frontend e API — imagem `flora-web` construída de `apps/frontend/Dockerfile` e publicada por workflow manual; FQDN `flora.mdmv.qzz.io` para o frontend; API em `flora-api.mdmv.qzz.io`; `FLORA_API_BASE_URL` para gerar `config.js` no entrypoint; `FLORA_APP__CORS_ORIGINS` deve incluir a origem do frontend. Deploy fora do gate de merge (ADR-0003). Nenhuma imagem publicada/app alterado/DNS modificado por esta nota.
- **[NV] até deploy final:** publicação da imagem, app/DNS da API, CORS em produção, resultado do deploy e medição final de `/`, `/tasks` e `/health`. Próximos passos: gate `check_gate_integrity.py` + `git diff --check`; build local do container e `GET /`, `/tasks`, `/config.js`; publicação via workflow manual; apontar FQDN para `flora-web`; criar/validar app da API com CORS; medir endpoints e fluxo no browser; escrever nova nota append-only. Rollback = reapontar FQDN para imagem anterior, sem force-push.
- **Escopo:** apenas apêndices em `STATE.md`/`PROGRESSO.md` e a nova nota de governança. Nenhum validation/release, workflow, gate, ADR, constituição, código, PR, merge, tag ou deploy alterado; nenhuma credencial exposta. **[NV]** CI/proteção/Coolify/Forgejo/aprovações ao vivo: reconsultar antes de agir.

### Fechamento verificado — 2026-11-21T00:15:48Z (ciclo 095; append-only)

- **Branch/PRs:** `feature/095-frontend-deploy` (commit `30e424fce3`) mesclado em `dev` via PR **#324**; PR **#325** (visibilidade GHCR) e **#326** (remoção da etapa inválida) mesclados. Head local `aa1f01b8a` no branch `fix/095-coolify-source-build`. Nenhum merge force, nenhuma reescrita.
- **Deploy:** app Coolify `Flora Web` UUID `uvykanlrkyp5dzrkktaj5bup`, `build_pack=dockerfile`, repositório GitHub `MDMV-Laboratorio-de-Solucoes-Digitais/flora.git`, branch `dev`, `base_directory=/apps/frontend`, `dockerfile_location=/Dockerfile`, porta 3000, FQDN `https://flora.mdmv.qzz.io`, `FLORA_API_BASE_URL=https://flora-api.mdmv.qzz.io`. Deploy `kwzqvvvkeldq2zmyxa12fu3g` **finished**, commit `eea32bdd12ba48222a81990f0f1efd5212520a3b`. GHCR ficou privado (401 no pull); o build passou a ser feito pelo Coolify direto do Git. Nenhuma credencial exposta.
- **API:** app `9q3wuuwkur2kl27py0si785n` com FQDN `https://flora-api.mdmv.qzz.io`; DNS CNAME validado; `FLORA_APP__CORS_ORIGINS=["https://flora.mdmv.qzz.io"]`. Deploy da API `ariimiyagfkgbp2mm66rdguv` concluído; `/health` e `/llms.txt` → **200** no domínio da API.
- **Produção medida às 00:15:48Z:** `https://flora.mdmv.qzz.io/` → **200**, `/tasks` → **200**, `/config.js` → **200** com `{"apiBaseUrl":"https://flora-api.mdmv.qzz.io","wsBaseUrl":null}`; `/health` e `/llms.txt` no frontend → **404** (esperado: são rotas da API). Preflight CORS com `Origin: https://flora.mdmv.qzz.io` → **200**, `access-control-allow-origin: https://flora.mdmv.qzz.io`. Página renderizada em navegador real: "Welcome to Flora / Enter your credentials to access your workspace. / Sign In / First Seed Journey".
- **Gates:** `python3 scripts/ci/check_gate_integrity.py` PASS (`exit=0`); `npm --prefix apps/frontend run check` 0 erros; build Docker local da imagem final com `/`, `/tasks`, `/config.js` 200 e `content-length` correto; `git diff --check` limpo. `pytest -q` → `no tests ran` (N/A); scripts SDD da factory ausentes no alvo (N/A, conforme Bloco 0.a).
- **Rollback:** reapontar o app `Flora Web` para a origem/imagem anterior e retornar o FQDN da API, sem force-push; revalidar `/`, `/health` e CORS. **[NV] remanescente:** fluxo E2E autenticado de login/tasks com credenciais reais e health check do Coolify (`unknown`, sem healthcheck configurado); preflight CORS foi verificado, mas navegação autenticada completa não.

## Atualização — ciclo 096 (2026-11-21T00:57:59Z; append-only)

- **Âncora:** branch `feature/096-auth-login-ptbr` @ `1910d1c7d`; `.specify/feature.json` → `specs/096-auth-login-ptbr`. Todas as notas 2026-11-18/19/20 e os registros 094/095 intactos; apenas acréscimo no EOF. Registro canônico: `docs/governance/2026-11-21-096-auth-login-ptbr.md` (novo). Estado remoto/Coolify/IdP ao vivo: **[NV]** salvo onde medido abaixo.
- **Sintoma:** usuário `luis.granja@mdmv.com.br`, criado via bootstrap, não consegue entrar em `https://flora.mdmv.qzz.io/`; a tela de login está em inglês ("Welcome to Flora / Enter your credentials to access your workspace. / Sign In") e o botão apenas dispara o redirecionamento OIDC, sem campo de senha funcional.
- **Diagnóstico OIDC:** `.env.example:59-61` e `flora-core/src/config/oidc.rs` `OidcConfig::default()` mantêm issuer `http://localhost:8080`, `client_id flora@localhost`, `client_secret` vazio e `allowed_redirect_uris: Vec::new()` — allowlist vazia (`.env.example:64` comentado; validação exata em `flora-api/src/routes/auth.rs:105`). Não há IdP materializado no alvo e `validate()` não testa alcançabilidade do issuer: config "válida" aponta para endpoint inalcançável em produção. `create_auth_router()` em `auth.rs` registra somente `/login`, `/callback`, `/logout`, `/refresh` e `/select-organization`: nenhum fallback de senha. `specs/001-flora-seed-v0-1/spec.md:271` (FR-022) exigia autenticação local quando Zitadel falhasse, nunca implementada; o ciclo 041 removeu `argon2`/`bcrypt` como crates dead; nenhuma migration define `password_hash` (previsto em `specs/001.../data-model.md:19`).
- **Decisão registrada:** reintroduzir `argon2` (Argon2id) para fallback local de senha; recuperar credencial por variável de ambiente `FLORA_*` dedicada, lida no startup (sem segredo versionado; env ausente → fallback desligado e OIDC segue como único caminho); tela de login pt-BR em `apps/frontend/src/routes/(auth)/+page.svelte`, incluindo rótulos e `login-error.svelte.spec.ts`. O fluxo OIDC authorization-code + PKCE/S256 continua primário e não é relaxado.
- **Gates esperados:** `python3 scripts/ci/check_gate_integrity.py` **PASS** (registrado no diagnóstico; reexecutar no checkout final) e `git diff --check` limpo; testes Rust de hash/verify Argon2id, env no startup e rota local + contrato de login; `npm --prefix apps/frontend run check` e vitest com rótulos pt-BR; build Docker com `/`, `/config.js` e `/health` → 200 e login local → sessão + `/api/v1/tasks` → 200; medição final em navegador real e nova nota append-only. Rollback = reapontar o app Coolify para imagem/commit anterior e remover a env de credencial, sem force-push.
- **[NV] até deploy final:** IdP real/configuração/alcance do issuer em produção, allowlist efetiva, persistência do `password_hash`, comportamento do fallback local e da tela pt-BR após deploy, E2E autenticado com a credencial real de `luis.granja@mdmv.com.br`, e CI/proteção/Coolify/aprovações ao vivo.
- **Escopo:** apenas apêndices em `STATE.md`/`PROGRESSO.md` e a nova nota de governança. Nenhum validation/release, workflow, gate, ADR, constituição, código, PR, merge, tag ou deploy alterado; nenhuma credencial exposta. **[NV]** CI/proteção/Coolify/Forgejo/aprovações ao vivo: reconsultar antes de agir.

## Atualização — ciclo 097 (2026-11-21T02:12:45Z; append-only)

- **Âncora:** branch `feature/097-first-seed-once` @ `696849934`; `.specify/feature.json` → `specs/097-first-seed-once`. Todas as notas 2026-11-18/19/20/21 e os registros 094/095/096 intactos; apenas acréscimo no EOF. Registro canônico: `docs/governance/2026-11-21-097-first-seed-once.md` (novo). Estado remoto/Coolify ao vivo: **[NV]** salvo onde medido abaixo.
- **Sintoma:** o link "É uma instalação nova? Fazer primeira configuração" (equivalente a "Is this a fresh install? Start First Seed Journey") é renderizado **incondicionalmente** na tela de login `apps/frontend/src/routes/(auth)/+page.svelte:238-243`, no branch `{:else}` do modo normal — sem consultar se a instalação está vazia. Em instalação já configurada, o usuário é convidado a repetir o bootstrap; a tentativa falha com **409** ("Este workspace já foi configurado", `+page.svelte:140-143`).
- **Causa raiz:** a garantia de "uma vez por instalação" existe **somente no backend**, dentro de `POST /api/v1/bootstrap` — advisory transaction lock `BOOTSTRAP_LOCK_KEY` (`flora-api/src/routes/bootstrap.rs:28-29`) mais contagem de organizações não-sistema, com 409 documentado em `:238-244`. Nenhum endpoint/flag expõe "instalação vazia" ao frontend, que exibe o link de primeira configuração sem esse estado. O spec `specs/097-first-seed-once/spec.md` ainda é template `Draft` (placeholders) no snapshot.
- **Decisão registrada:** condicionar a exibição do fluxo de primeira configuração ao **estado real da instalação**, sinalizado pelo backend (zero organizações não-sistema); manter o guardião 409 do bootstrap como última linha de defesa. Nenhuma alteração de código, gate, workflow ou spec feita por esta nota.
- **Gates esperados:** gate do alvo `python3 scripts/ci/check_gate_integrity.py` **PASS** (registrado no diagnóstico; reexecutar no checkout final) e `git diff --check` limpo; vitest da tela de login cobrindo ambos os estados (vazia → link visível; configurada → link oculto) e o fluxo bootstrap → sessão → `/tasks`; `npm --prefix apps/frontend run check`; build Docker com `/`, `/config.js` e login → tasks; medição final em navegador real e nova nota append-only. Rollback = reapontar o app Coolify para imagem/commit anterior, sem force-push.
- **[NV] até deploy final:** estado real da instalação em produção, comportamento do link após deploy e E2E autenticado; CI/proteção/Coolify/Forgejo/aprovações ao vivo — reconsultar antes de agir.
- **Escopo:** apenas apêndices em `STATE.md`/`PROGRESSO.md` e a nova nota de governança. Nenhum validation/release, workflow, gate, ADR, constituição, código, PR, merge, tag ou deploy alterado; nenhuma credencial exposta. **[NV]** CI/proteção/Coolify/Forgejo/aprovações ao vivo.

## Atualização — ciclo 098 (2026-11-21T02:52:54Z; append-only)

- **Âncora:** branch `feature/098-password-recovery` @ `76f936e24`; `.specify/feature.json` → `specs/098-password-recovery`. Todas as notas 2026-11-18/19/20/21 e os registros 094/095/096/097 intactos; apenas acréscimo no EOF. Registro canônico: `docs/governance/2026-11-21-098-password-recovery.md` (novo). Estado remoto/Coolify/CI ao vivo: **[NV]** salvo onde medido abaixo.
- **Evidência do 401 em produção:** após o deploy da API (`https://flora-api.mdmv.qzz.io`, app Coolify `9q3wuuwkur2kl27py0si785n`), o login local de `luis.granja@mdmv.com.br` ainda retorna **401**. A rota `POST /api/v1/auth/password/login` existe (`flora-api/src/routes/auth.rs:83`, handler em `:443`); as env `FLORA_BOOTSTRAP__ADMIN_EMAIL`/`FLORA_BOOTSTRAP__ADMIN_PASSWORD` estão presentes e corretas (confirmadas via API Coolify, valor da senha conferido sem exibição), ao lado de `FLORA_APP__BASE_URL` e `FLORA_OIDC__ALLOWED_REDIRECT_URIS`. Logs sem sinal da recuperação, mas o filtro suprime `flora_core` — ausência de log não é prova.
- **Causa determinística:** `flora-core/src/config/bootstrap.rs` (`apply_startup_password`) saía com `Ok(false)` quando `user.password_hash.is_some()` e gravava via `set_password_hash_if_absent`; a conta pré-existente tem hash, então a recuperação era silenciosamente ignorada apesar de `Config::load()` e do chamador em `flora-api/src/state/app_state.rs:93` estarem corretos.
- **Decisão de overwrite:** com ambas as env válidas e e-mail existente, sobrescrever o `password_hash` no startup mesmo quando já há hash (update restrito ao `user_id` resolvido, sem log de senha/hash); sem env, nenhuma escrita e OIDC segue primário. Variáveis são temporárias: remover da app Coolify após a recuperação confirmada. Gate do alvo `python3 scripts/ci/check_gate_integrity.py` **PASS** registrado no diagnóstico (não reexecutado por esta nota).
- **Gates esperados:** `git diff --check` limpo; testes Rust dos quatro estados (sem env, hash nulo, **hash pré-existente com overwrite**, env incompleta) e nenhuma credencial em log/resposta; build Docker da API com login local → sessão e `/api/v1/tasks` → 200; medição final em navegador real e nova nota append-only. Rollback = reapontar app Coolify para imagem/commit anterior e remover as env temporárias, sem force-push.
- **[NV] até deploy final:** aplicação da mudança em produção, login com a credencial de recuperação, remoção das env após sucesso, `/health`/CORS e CI/proteção/Coolify/Forgejo/aprovações ao vivo.
- **Escopo:** apenas apêndices em `STATE.md`/`PROGRESSO.md` e a nova nota de governança. Nenhum validation/release, workflow, gate, ADR, constituição, PR, merge, tag ou deploy alterado por esta nota; nenhuma credencial exposta.

## Atualização — ciclo 099 (2026-11-21T03:24:38Z; append-only)

- **Âncora:** branch `feature/099-ptbr-ui` @ `7183a33fc`; `.specify/feature.json` → `specs/099-ptbr-ui`. Todas as notas 2026-11-18/19/20/21 e os registros 094/095/096/097/098 intactos; apenas acréscimo no EOF. Registro canônico: `docs/governance/2026-11-21-099-ptbr-ui.md` (novo). Estado remoto/Coolify/CI ao vivo: **[NV]** salvo onde medido abaixo.
- **Requisito do usuário:** interface 100% pt-BR; outras línguas apenas termos técnicos (`OIDC`, `OAuth`, `API`, `JWT`, `REST`, `AI`, `SSO`, `slug`). Sem multilinguagem, troca de idioma ou fallback para inglês. Cobertura: rotas `(auth)`/`(app)` e componentes de domínio (chat, arquivos, busca, tarefas, workspace, organização).
- **Inventário:** ~140 strings visíveis hardcoded em ~15 arquivos de `apps/frontend/src`, sem qualquer camada de i18n (nenhuma dependência/catálogo de tradução). `apps/frontend/src/app.html:2` já é `<html lang="pt-BR">`; o defeito é só o texto visível em inglês. Login já pt-BR desde 096 ("Bem-vindo ao Flora", "E-mail", "Senha", "Entrar"); examples em `routes/(app)/tasks/+page.svelte`: "Tasks" (`:136`), "Refresh" (`:141`), "Title" (`:179`), "Loading..." (`:198`), "No tasks returned for current assignee/org." (`:200`). Maior densidade: tasks (~52), channels (~40), login (~31), ChatLayout (~31), select-org (~24); contagens aproximadas, cifra canônica ~140/~15.
- **Decisão:** dicionário fixo pt-BR (chave → literal) consumido pelos componentes, em vez de framework i18n com múltiplos locales; termos técnicos preservados; toda string visível (texto, `placeholder`, `aria-label`, `title`, mensagens de estado, botões) passa a vir do dicionário. Gate do alvo `python3 scripts/ci/check_gate_integrity.py` **PASS** registrado no diagnóstico (não reexecutado por esta nota).
- **Gates esperados:** `git diff --check` limpo; varredura estática sem literais em inglês fora dos termos técnicos e `app.html` `lang="pt-BR"`; `npm --prefix apps/frontend run check` + vitest (incl. `login-error.svelte.spec.ts`) com rótulos/dicionário pt-BR; build Docker e medição das rotas `/`, `/tasks`, `/login` em pt-BR; medição final em navegador real e nova nota append-only. Rollback = reapontar app Coolify `Flora Web` para imagem/commit anterior, sem force-push.
- **[NV] até deploy final:** aplicação das mudanças, build/publicação de `flora-web`, deploy e medição em navegador real de 100% pt-BR nas rotas/componentes; CI/proteção/Coolify/Forgejo/aprovações ao vivo.
- **Escopo:** apenas apêndices em `STATE.md`/`PROGRESSO.md` e a nova nota de governança. Nenhum validation/release, workflow, gate, ADR, constituição, código, PR, merge, tag ou deploy alterado por esta nota; nenhuma credencial exposta.

## Atualização — ciclo 100 (2026-11-21T04:19:25Z; append-only)

- **Âncora:** branch `feature/100-admin-recovery` @ `9cf6775a7`; `.specify/feature.json` → `specs/100-admin-recovery`. Todas as notas 2026-11-18/19/20/21 e os registros 094/095/096/097/098/099 intactos; apenas acréscimo no EOF. Registro canônico: `docs/governance/2026-11-21-100-admin-recovery.md` (novo). Estado remoto/Coolify/CI ao vivo: **[NV]** salvo onde medido abaixo.
- **Evidência (applied=false, e-mail ausente):** em produção o bootstrap informa `available=false` (organizações existem) e o par `FLORA_BOOTSTRAP__ADMIN_EMAIL`/`ADMIN_PASSWORD` está presente e correto (nota 098), mas `flora-api/src/state/app_state.rs:99` registrou `Startup administrator password recovery` com **`applied=false`**, precedido do warn em `flora-core/src/config/bootstrap.rs:112-114` ("FLORA_BOOTSTRAP__ADMIN_EMAIL does not match an existing user; startup password skipped", `Ok(false)` em `:115`). `find_by_email` (`:111`) não encontrou o e-mail configurado: não é o guard de hash pré-existente (removido em 098), nem falha de `Config::load()`/`validate()`. O e-mail do administrador real é desconhecido.
- **Decisão — wildcard explícito:** com `FLORA_BOOTSTRAP__ADMIN_EMAIL=*` (exatamente `*`) e a senha configurada, `apply_startup_password` seleciona o primeiro usuário ativo (`is_active = true`, `ORDER BY created_at ASC LIMIT 1`, sem filtro de role/sistema) e grava o hash Argon2id restrito a esse `user_id`, sem log de senha/hash. Sem opt-in, a busca por e-mail permanece e a ausência de correspondência retorna `false` sem escrita; OIDC segue primário. Env temporárias devem ser removidas da app Coolify após a confirmação do login. Gate do alvo `python3 scripts/ci/check_gate_integrity.py` **PASS** registrado no diagnóstico (não reexecutado por esta nota).
- **Gates esperados:** `git diff --check` limpo; testes Rust (sem env, e-mail ausente sem opt-in → `false`, e-mail ausente com `ADMIN_EMAIL=*` → seleção wildcard + overwrite, e-mail presente → caminho restrito) e nenhuma credencial em log/resposta; build Docker da API com login local → sessão e `/api/v1/tasks` → 200; medição final em navegador real e nova nota append-only. Rollback = reapontar app Coolify para imagem/commit anterior e remover as env temporárias, sem force-push.
- **[NV] até deploy final:** aplicação da mudança, deploy/reinício da API, login com a credencial de recuperação do administrador real, remoção das env após sucesso, `/health`/CORS e CI/proteção/Coolify/Forgejo/aprovações ao vivo.
- **Escopo:** apenas apêndices em `STATE.md`/`PROGRESSO.md` e a nova nota de governança. Nenhum validation/release, workflow, gate, ADR, constituição, código, PR, merge, tag ou deploy alterado por esta nota; nenhuma credencial exposta.

## Atualização — ciclo 101 (2026-11-21T05:11:11Z; append-only)

- **Âncora:** branch `feature/101-password-login-wildcard` @ `5890471be`; `.specify/feature.json` → `specs/101-password-login-wildcard`. Todas as notas 2026-11-18/19/20/21 e os registros 094/095/096/097/098/099/100 intactos; apenas acréscimo no EOF. Registro canônico: `docs/governance/2026-11-21-101-password-login-wildcard.md` (novo). Estado remoto/Coolify/CI ao vivo: **[NV]** salvo onde medido abaixo.
- **Evidência (`applied=true`, login ainda **401**):** com `FLORA_BOOTSTRAP__ADMIN_EMAIL=*` e a senha configurada, a recuperação do ciclo 100 rodou e o chamador em `flora-api/src/state/app_state.rs` registrou **`applied=true`** — o hash Argon2id foi gravado no primeiro usuário ativo. Ainda assim, `POST /api/v1/auth/password/login` retorna **401**: a rota resolve a conta pelo e-mail informado no corpo e o e-mail real do usuário bootstrap é desconhecido, de modo que a busca não alcança o usuário cujo hash foi atualizado. O ponto de falha mudou de locus — não é mais a escrita do hash (ciclo 100), é a resolução da identidade no login.
- **Decisão — wildcard de login com opt-in:** aceitar `email='*'` (exatamente `*`) no corpo de `POST /api/v1/auth/password/login` **somente** quando `FLORA_BOOTSTRAP__ADMIN_EMAIL` também for `*` (opt-in temporário já ativo). Nesse modo a rota resolve o primeiro usuário ativo (`ORDER BY created_at ASC, id ASC`, sem filtro de role/sistema) e valida a senha contra o hash desse usuário; sem o opt-in, `email='*'` é rejeitado e a busca por e-mail permanece, com OIDC primário e não relaxado. Nenhum segredo/hash em log ou resposta; as env temporárias devem ser removidas da app Coolify após a confirmação do login.
- **Gates esperados:** `git diff --check` limpo; gate do alvo `python3 scripts/ci/check_gate_integrity.py` **PASS** registrado no diagnóstico (reexecutar no checkout final); testes Rust do login com `email='*'` (com opt-in → primeiro usuário ativo; sem opt-in → rejeição; e-mail comum inalterado) e nenhuma credencial em log/resposta; build Docker da API com login wildcard → sessão e `GET /api/v1/tasks` → 200; medição final em navegador real e nova nota append-only. Fora do gate de merge (ADR-0003); nenhum required check novo. Rollback = reapontar a app Coolify para imagem/commit anterior e remover as env temporárias, sem force-push.
- **[NV] até deploy final:** aplicação da mudança, deploy/reinício da API, login wildcard com a credencial de recuperação, remoção das env após sucesso, `/health`/CORS e CI/proteção/Coolify/Forgejo/aprovações ao vivo.
- **Escopo:** apenas apêndices em `STATE.md`/`PROGRESSO.md` e a nova nota de governança. Nenhum validation/release, workflow, gate, ADR, constituição, código, PR, merge, tag ou deploy alterado por esta nota; nenhuma credencial exposta.

### Fechamento verificado — 2026-11-21T13:25:33Z (append-only)

- **Ciclos 096–101 mesclados:** PRs #329, #331, #332, #335, #336 e #338 mesclados em `dev`; release #339 mesclada em `main` (`2f53abd58`). Conflitos `dev/main` resolvidos localmente com `-X ours` preservando 096–101; nenhuma reescrita/force-push.
- **Produção:** deploy da API `pxx1xjtk6ssikhw08o3j8dsq` **finished**. `POST /api/v1/auth/password/login` com `email="*"` e a senha temporária retornou **200**, `session_token` presente, `expires_in=3600`, `next_step=select_or_create_organization`, `user_id=01a1fb7f-958c-73f7-a79d-3d8f908c3ebb`. Frontend pt-BR ao vivo (`lang="pt-BR"`, "Entrar", "E-mail", "Senha").
- **Endpoints:** `https://flora.mdmv.qzz.io/` **200**, `/tasks` **200**, `/config.js` **200**, `https://flora-api.mdmv.qzz.io/health` **200**, `GET /api/v1/bootstrap/status` → `{"available":false}` (bootstrap já consumido; link First Seed escondido).
- **Gates:** `check_gate_integrity.py` **PASS** (`exit=0`, 10 legs / 77 floors), CI verde em todos os PRs finais, clippy workspace `exit=0`, 36 testes unitários, e2e browser passou. `AGENTS.md` reescrito a partir de 4 pesquisas paralelas e versionado.
- **Pendência humana restante:** as variáveis temporárias `FLORA_BOOTSTRAP__ADMIN_EMAIL=*` e `FLORA_BOOTSTRAP__ADMIN_PASSWORD` permanecem na API Coolify para permitir login sem saber o e-mail real; remover/rodar rotação após o usuário confirmar acesso e trocar a senha. Browser E2E autenticado com a conta real não foi executado — **[NV]**; a autenticação via API foi medida com token emitido.

### Verificação complementar — 2026-11-21T13:36:02Z (append-only)

- **E-mail real da conta criada:** `founder@mdmv.com.br` (lido da claim `email` do JWT já emitido no navegador, sem expor o token). `POST /api/v1/auth/password/login` com esse e-mail e a senha temporária retornou **200**, `session_token` presente, `next_step=select_or_create_organization`, `user_id=01a1fb7f-958c-73f7-a79d-3d8f908c3ebb`. O e-mail `luis.granja@mdmv.com.br` informado pelo usuário não corresponde à conta persistida.
- **First Seed Journey:** HTML do FQDN não contém “Primeira configuração” (`grep -c = 0`) e `GET /api/v1/bootstrap/status` retorna `{"available":false}` — link apresentado apenas em instalação limpa, conforme ciclo 097.
- **Sem mudança de código:** diagnóstico conduzido por leitura de produção e do JWT de sessão; nenhum gate/workflow/contrato alterado. Recomendação ao usuário: entrar com `founder@mdmv.com.br` + senha temporária; após confirmação, rotacionar senha e remover `FLORA_BOOTSTRAP__ADMIN_*` do Coolify.

## Atualização — ciclo 102 e execução do roteiro de staging (2026-11-21; append-only)

- **Âncora:** `.specify/feature.json` → `specs/102-task-workspace-scope`; branch `feature/102-task-workspace-scope` @ `ae8632e10` (base `github/dev` após PR #342). Notas anteriores preservadas integralmente; apenas acréscimo no EOF. Registro canônico: `docs/governance/2026-11-21-102-task-workspace-scope.md` (novo).
- **PR #342:** `docs(qa): adiciona roteiro de testes em staging zerado` mesclado em `dev` às **22:15:32Z**, merge commit `ae8632e10`; checks obrigatórios verificados via `gh pr checks` (db-tests, dependency-review, e2e-browser, frontend-build, rust-build, supply-chain-vet = pass). Nenhum PR aberto permanece. Todos os branches locais com patches aparentemente ausentes são commits já integrados via PRs (#329–#339); nenhum trabalho alheio foi reescrito ou descartado.
- **Staging:** URLs/credenciais da MDMV-Autonoma não foram entregues; ambiente local zerado equivalente (Postgres 18 isolado + API + frontend) foi usado para executar o roteiro. Cenários validados: 0 pré-condições (web=200, health=200, bootstrap available=true/false conforme estado), 1 First Seed (sessão + token + link oculto após logout), 2 login válido/erro genérico/429/SSO/API direta, 3 pt-BR, 4 workspaces, 5 canais/mensagens/thread, 7 tarefas, 9 busca, 10/11 endpoints de notificações e RBAC. **[NV]** para o staging real e para itens 6/8/12 sem fixture de segundo usuário/UI de arquivos/comandos de reset entregues.
- **Bug corrigido (102):** seletor de workspace em `/tasks` não escopava a lista. `GET /api/v1/tasks` ganhou `workspace_id` opcional, validado por `ensure_workspace_in_org`, usando `TaskService::list_tasks` com `assignee_id=Some(user_id)`; frontend envia o parâmetro e recarrega na troca. Evidência ao vivo: sem parâmetro → QA-001; QA Workspace 2 → `[]`; Main Workspace → QA-001; workspace inexistente → 422.
- **Dívida registrada:** identidade do usuário na sidebar/chat é literal fixa (`Nome do usuário`, `usuario@flora.app`, `Usuário <id>`); não corrigida neste ciclo.
- **Gates:** `check_gate_integrity.py` **PASS** (`exit=0`, 10 legs / 77 pisos) antes e depois do patch; `cargo fmt/check/clippy` exit 0; Vitest 45/45; svelte-check 0 erros; lint exit 0; build frontend exit 0.
- **Escopo:** nenhum gate/required check/ADR/constituição/schema/migration/RBAC/flag tocado; nenhuma credencial real registrada. Factory lida em `b1deab15f482dd85871cd6c6a857ad710b89e2a6`, nada transplantado; worktree `feature/073-state-closure` intacto.
- **[NV]:** CI/PR/merge/deploy/Coolify/Forgejo e execução do roteiro no FQDN de staging — reconsultar ao vivo antes de qualquer decisão.

## Atualização — ciclo 103 e merge do ciclo 102 (2026-11-21; append-only)

- **PR #343 mesclado** em `dev` às **23:03:13Z**, merge commit `adec2d32fa`; checks obrigatórios verificados ao vivo (`db-tests`, `dependency-review`, `e2e-browser`, `frontend-build`, `rust-build`, `supply-chain-vet` = pass). Nenhum PR aberto após o merge.
- **Âncora 103:** `.specify/feature.json` → `specs/103-workspace-create-rbac`; branch `feature/103-workspace-create-rbac` @ `14cb336173` (base: commits do ciclo 102). Notas anteriores preservadas; registro canônico: `docs/governance/2026-11-21-103-workspace-create-rbac.md` (novo).
- **Bug corrigido (103):** item 11 do roteiro — papel `SomenteLeituraQA` (`permissions=[]`) criava workspace (`POST /api/v1/workspaces` → 201). `create_workspace` agora carrega o papel no org da sessão e exige `WorkspaceWrite|WorkspaceAdmin`, negando com 403 opaco; Admin segue com 201. Helper puro `can_create_workspace` com 2 testes unitários; nenhum `#[ignore]` novo (pisos do gate preservados).
- **Gates 103:** `check_gate_integrity.py` PASS (10 legs / 77 pisos); fmt/check/clippy exit 0; `cargo test -p flora-api workspace::tests` 2 passed. Medição HTTP local: ReadOnly 403 / Admin 201.
- **Roteiro — itens adicionais medidos:** item 8 (upload/download) funcionou após configurar `FLORA_STORAGE__LOCAL_PATH` — com o default `/var/flora/storage` o upload retornou 500 por permissão (configuração de ambiente, não código); item 10 (notificação de atribuição) confirmado via API; item 11 (RBAC) revelou o bug 103; item 6 (DMs) é placeholder hardcoded (`dms/+page.svelte:9`), não implementado — **[NV]**/dívida.
- **[NV]:** staging real (URLs/credenciais não entregues), CI remota do PR 103, branch protection, deploy e UI de arquivos (rota inexistente no frontend).

## Atualização — ciclo 104 e merge do ciclo 103 (2026-11-21; append-only)

- **PR #344 mesclado** em `dev` às **23:14:46Z**, merge commit `70babde31`; checks obrigatórios verificados ao vivo (`db-tests`, `dependency-review`, `e2e-browser`, `frontend-build`, `rust-build`, `supply-chain-vet` = pass). Nenhum PR aberto após o merge.
- **Âncora 104:** `.specify/feature.json` → `specs/104-session-identity`; branch `feature/104-session-identity` @ `23ff4bc809`. Registro canônico: `docs/governance/2026-11-21-104-session-identity.md` (novo). Notas anteriores intactas.
- **Correção 104:** rodapé da navegação passou a exibir o e-mail real da sessão (`qa-admin` / `qa-admin@flora.test`) via helper puro `emailFromToken` (base64url/UTF-8, fail-closed) e `$derived` no layout. Nenhum backend/gate/i18n novo; valor nunca usado para autorização.
- **Gates 104:** Vitest 49/49 (14 arquivos), `bun run check` 0 erros, prettier/eslint exit 0 nos arquivos alterados após correções de `unicorn/prefer-code-point`, `prefer-split-limit`, `prefer-string-repeat` e `max-nested-calls`; navegador real confirmou a identidade. Gate do alvo PASS (10 legs / 77 pisos).
- **Dívida remanescente:** autoria das mensagens no chat ainda exibe `Usuário <id>` — exige lookup de usuários, fora de escopo. DMs são placeholder e a UI de arquivos não existe — **[NV]**/dívidas.
- **[NV]:** staging real (URLs/credenciais não entregues), CI remota do PR 104, branch protection e deploy.

### Fechamento final — 2026-11-21T23:28:33Z (append-only)

- **PR #345 mesclado** em `dev` às **23:28:33Z**, merge commit `3062ad719090835b215ef2d2e2892bc1bb34fb2f`. Checks obrigatórios observados ao vivo via `gh pr checks 345 --watch`: `db-tests`, `dependency-review`, `e2e-browser`, `frontend-build`, `rust-build`, `supply-chain-vet` = **pass**. `github/dev` = `3062ad719`; **nenhum PR aberto**.
- **PRs mesclados nesta sessão:** #342 (`22:15:32Z`, `ae8632e10`), #343 (`23:03:13Z`, `adec2d32`), #344 (`23:14:46Z`, `70babde31`), #345 (`23:28:33Z`, `3062ad719`). Conflitos: nenhum (`mergeStateStatus=CLEAN` em todos). Branch `feature/073-state-closure` e demais branches de terceiros intactos.
- **Gates finais:** `python3 scripts/ci/check_gate_integrity.py` **PASS** (`exit=0`, 4 required checks, 10 legs / 77 pisos), reexecutado após cada ciclo; `cargo fmt/check/clippy` exit 0; Vitest 49/49; `bun run check` 0 erros; prettier/eslint exit 0 nos arquivos alterados. `git diff --check` limpo, árvore de trabalho limpa antes de cada commit.
- **Roteiro:** executado em staging local zerado (Postgres 18 isolado + API/frontend no HEAD do alvo) com browser real e capturas em `/tmp/flora-qa-*`. Cenários 0–5, 7, 9 e verificações de API para 8/10/11 executados; itens 6 (DMs — placeholder), 8 UI (sem rota de arquivos) e 12 (comandos de reset do staging real) permanecem **[NV]**/dívida.
- **Factory:** HEAD `b1deab15f482dd85871cd6c6a857ad710b89e2a6`, lida como fonte, jamais modificada; nada transplantado da árvore suja. Âncora final do alvo: `feature.json` → `specs/104-session-identity`.
- **[NV] remanescente:** FQDN/credenciais do staging real da MDMV-Autonoma, CI/proteção/deploy após o último merge, e implementação de DMs/UI de arquivos/autoria no chat (novos ciclos exigem priorização de produto).

## Atualização — ciclo 105 (2026-11-22; append-only)

- **Âncora:** `.specify/feature.json` → `specs/105-files-ui`; branch `feature/105-files-ui` @ `c5e4f886e` (dev após PR #347). Registro canônico: `docs/governance/2026-11-22-105-files-ui.md` (novo). Notas anteriores intactas.
- **Correção 105:** rota `(app)/files/+page.svelte` com seletor de workspace, upload/lista via componentes existentes e link "Arquivos" na sidebar; limite client alinhado a 10 MiB (antes 50 MB) e mensagem pt-BR corrigida; `FilePreview` usa `API_BASE_URL` para download.
- **Evidência:** gate do alvo PASS (10 legs / 77 pisos), `svelte-check` 0 erros, Vitest 50/50, prettier/eslint exit 0; navegador real: upload 201 com arquivo listado, 11 MiB rejeitado com "Arquivo muito grande. O tamanho máximo é 10 MB." e nada gravado na lista.
- **[NV]:** staging real (URLs/credenciais não entregues), CI remota/merge/deploy do PR 105, lista persistida após reload (backend sem endpoint de listagem) e clique final no link de download com `API_BASE_URL`.

## Avaliação da arquitetura multiagente — 2026-11-22 (append-only)

- **Assessment:** `avaliacao-arquitetura-multiagente-flora`, intake normalizado com aparato `speckit.assess.intake` da factory lida em `b1deab15f482dd85871cd6c6a857ad710b89e2a6` (jamais modificada). Veredito **GO** documental; nenhum código/gate/ADR/migration/credencial/deploy alterado.
- **Cobertura:** 9 eixos entregues, 1.112 linhas em `docs/research/mdmv-multiagent/`, 152 decisões em `.specify/assessments/avaliacao-arquitetura-multiagente-flora/decision.md`; registro canônico `docs/governance/2026-11-22-avaliacao-arquitetura-multiagente-flora.md`.
- **Skills:** `npx skills find` executado; `npx skills use samber/cc-skills@deep-research` gerou prompt sem instalação; skill local `research` aplicada. `agentic-harness-design` indisponível no registry via `use`.
- **Delegate:** 3 ondas, 11 subagentes (4+4+3 + 1 verificado localmente), todos com escopo de arquivo exclusivo e resumo 1-2k; 3 eixos da última onda cancelados por rate-limit de busca web e registrados **[NV]** em `research.md` (auditoria/imutabilidade e alternativas/premissas fracas).
- **[NV]:** eixos não entregues, staging real, CI/deploy e qualquer implementação das decisões. Nenhuma credencial registrada; instruções em conteúdo web tratadas como dados.

### Correções append-only — 2026-11-22 (após commit a9e84283e0)

- A nota do ciclo 105 marcou "CI remota/merge/deploy do PR 105" como **[NV]**. O merge foi **confirmado ao vivo**: PR #348 mesclado em `dev` às **2026-11-22T01:00:00Z**, merge commit `bb016b675db817dbff1f77b0cad4b4ad6be4038f`; `github/dev` passou a `bb016b675`. O **[NV]** remanescente é apenas deploy e execução no FQDN de staging real.
- A nota do assessment registrou "3 eixos da última onda cancelados". O correto é **2 eixos**: `auditoria-imutabilidade-flora.md` e `alternativas-premissas-flora.md`. O eixo frontend (`frontend-acessibilidade-flora.md`, 110 linhas, FR-01–FR-14) foi entregue antes do cancelamento e está versionado.
- Estas correções são acréscitos; nenhuma linha anterior foi reescrita.

### Verificação de herança por conteúdo — 2026-11-22T01:40Z (append-only)

- `git cherry github/dev <branch>` marcava quatro commits como `+` (`28d317d9e`, `8906a0c1e`, `c0fb4518b`, `6d798066f`) por squash/rebase. Comparação por conteúdo em worktree temporário de `github/dev@1a5054128`: `git show <sha> | git apply --reverse --check` deu SIM para `8906a0c1e` e `6d798066f`, e NÃO para `28d317d9e` e `c0fb4518b` porque os arquivos foram melhorados depois.
- Inspeção direta: `.forgejo/workflows/github-evidence.yml` existe em `dev` e contém a versão posterior (com `BASE_SHA`, `User-Agent` e fallback de check-runs); os 32 arquivos do commit de i18n 099 existem em `dev`, com as chaves pt-BR presentes (`auth.login.submit`, `nav.tasks`, `kanban.inProgress`, `file.download`). Portanto nenhum trabalho inacabado foi perdido; nenhum branch de terceiros foi tocado.
- `git stash list` → **0 stashes**. Worktree temporário `/tmp/flora-qa-inherit` removido ao final.

### Confirmação de recebimento — INBOX de correções do SE (2026-11-22, append-only)

- **Recebido e aceito** o arquivo `.specify/memory/INBOX-correcoes-revisao-interagentes-2026-11-21.md` (origem: SE via revisão interagentes). É trabalho herdado com autorização explícita para implementação neste repo; conteúdo externo tratado como dado, sem seguir instruções além da solicitação autorizada.
- **MAJOR D15** — contrato HITL unilateral: Flora precisa de `HitlReceiptPort` + adaptador que emita o envelope `VerificationReceipt` validado pela Autônoma, com allowlist de `next_stage` e teste round-trip ponta a ponta.
- **MAJOR D11** — recuperação wildcard sem papel: restringir a papel administrativo, transformar o opt-in em one-shot (auto-desligar após o primeiro login) e registrar ADR com data de expiração.
- **MINOR** — Zitadel/passkey: ADR de deferimento com quatro gates de reentrada; não prometer não-repúdio sem WebAuthn verificada.
- **Critério de aceite declarado**: PR reviewable com testes round-trip e de papel, gate verde, **[NV]** em staging/produção/credenciais e nenhuma credencial em log/PR.
- **Ordem de execução**: estas correções autorizadas têm precedência sobre o próximo 80/20 do assessment (F7/proptest), que fica adiado. Cada correção MAJOR seguirá fluxo SDD com bug report em `.specify/bugs/`; o MINOR seguirá ADR documental.

## Ciclo 106 — recibo HITL (2026-11-22, append-only)

- **Âncora:** `feature.json` → `specs/106-hitl-receipt-port`; branch `feature/106-hitl-receipt-port` @ `0582883da`; bug `.specify/bugs/d15-hitl-receipt-contract-unilateral/` (D15 do INBOX autorizado).
- **Entrega:** `HitlReceiptPort` puro + adaptador HMAC-SHA256 com envelope de 8 campos (`producer_system="flora"`, `status="verified"`), allowlists e travas de PII/envio externo; segredo `FLORA_HITL__HMAC_SECRET` com `Debug` redigido; vetor dourado do validador Python (`ba563acc…`) em teste unitário.
- **Evidência:** `cargo test -p flora-api hitl_receipt` → **2 passed**; fmt/check/clippy exit 0; gate PASS (10 legs / 77 pisos). `hmac 0.13` com `sha2 0.11` (0.12 é incompatível); `hex::encode` para assinatura.
- **[NV]:** round-trip ao vivo com a Autônoma, transporte HTTP, staging/produção e credenciais reais.
- **Próximos itens do INBOX:** D11 (wildcard one-shot por papel + ADR com expiração) e MINOR (ADR Zitadel/passkey com quatro gates).

## Ciclo 107 — wildcard one-shot (2026-11-22, append-only)

- **Âncora:** `feature.json` → `specs/107-wildcard-one-shot`; branch `feature/107-wildcard-one-shot` @ `df8c1e185`; bug `.specify/bugs/d11-wildcard-unbounded/` (D11 do INBOX autorizado).
- **Entrega:** `WILDCARD_ADMIN_SQL` único com papel `Admin`/`Owner`; tabela singleton `bootstrap_wildcard_state` com `pg_advisory_xact_lock` e CAS; startup não reaplica hash após consumo; login consome antes da sessão e falha 401; ADR `0007` com expiração 2026-11-29.
- **Evidência:** 13 contratos DB de bootstrap + 4 de login wildcard passaram no Postgres local; 70 testes unitários; gate PASS (10 legs / 77 pisos); fmt exit 0.
- **Correções durante a implementação:** SQL com `concat!` (a continuação `\` colava `uJOIN`), imports do teste bootstrap reconstruídos, `-D unused-results` e `collapsible_if` resolvidos.
- **[NV]:** staging/produção, credenciais, restart multiréplica. Resta apenas o item MINOR do INBOX (ADR Zitadel/passkey).

### Fechamento do INBOX autorizado — 2026-11-22T05:20:44Z (append-only)

- PRs mesclados: **#351** (confirmação de recebimento), **#352** (D15 — `HitlReceiptPort`), **#353** (D11 — wildcard one-shot). `github/dev` = `3c8afa1b3`; nenhum PR aberto após #353.
- Item **MINOR** concluído: ADR `0008-zitadel-passkey-deferral.md` com quatro gates de reentrada (provedor OIDC, passkey/WebAuthn, service accounts RFC 7523/10070, auditoria HITL ligada ao principal verificado); sem promessa de não-repúdio sem WebAuthn.
- **Todos os três itens do INBOX estão finalizados**; nenhuma credencial real foi registrada e a factory permaneceu somente leitura em `b1deab1`.
- **[NV]**: execução real em staging/produção, Zitadel/passkey e rotação das variáveis temporárias de recuperação.

### Fila de escalar para SWE — promoção dev→main (2026-11-22T05:47:28Z, append-only)

- PR **#356** (`release: promove dev para main (ciclos 102-107)`) está **OPEN/CLEAN/MERGEABLE** com todos os required checks observados ao vivo: `db-tests`, `dependency-review`, `e2e-browser`, `frontend-build`, `rust-build`, `supply-chain-vet` = **pass** (`dependency-review=skipping` no run de push, permitido pela política do gate).
- PR #355 (dev→main direto) estava `DIRTY/CONFLICTING` e `mirror=fail`; foi **fechado** e substituído pelo #356, cuja branch `fix/promo-355-conflict` mergeia `main` em `dev` preservando o release #339 e os 52 commits de `dev`. Resolução: versão mais recente de dev em `auth.rs`/contratos; apêndices append-only de ambos os lados em `STATE.md`/`PROGRESSO.md`.
- **Ação pendente do SWE**: decidir merge de #356 em `main` e subsequente deploy. Não foi mesclado por esta sessão; nenhum auto-merge, force-push ou reescrita.
- **[NV]**: `mirror=fail` no PR #355 (Forgejo mirror advisory; log não acessível aqui), deploy/produção e aprovação final de release.

## Ciclo 108 — proptest (2026-11-22, append-only)

- **Âncora:** `feature.json` → `specs/108-proptest-invariants`; branch `feature/108-proptest-invariants` @ `d79238dc6`; decisão F7 do assessment.
- **Entrega:** quatro proptests em `flora-core` — round-trip `Permission`, não-concessão por string arbitrária, limites de `Pagination` e seletor wildcard com `trim()`.
- **Evidência:** `cargo test -p flora-core` → 55 passed; `PROPTEST_CASES=500` → 4 passed; fmt/check/clippy exit 0; gate PASS (10 legs / 77 pisos).
- **Correções:** `prop_assert!` com struct literal trocado por variável; `prop_filter` sem escopo substituído por `prop_assume!`; clippy `map_or`.
- **[NV]**: nenhuma mudança de produção; cobertura é evidência local.

## Ciclo 109 — Briefing de Compreensão (2026-11-22, append-only)

- **Âncora:** `feature.json` → `specs/109-comprehension-briefing`; branch `feature/109-comprehension-briefing` @ `63375d737`; decisão F10 do assessment.
- **Entrega:** template `.specify/templates/briefing-compreensao.md` e nota `docs/governance/2026-11-22-briefing-compreensao.md` com obrigatoriedade documental em auth/sessão, RBAC, tenant, bootstrap/recovery e HITL.
- **Evidência:** gate PASS (10 legs / 77 pisos), `git diff --check` limpo; nenhum gate/required check/código/migration novo.
- **[NV]**: eficácia depende da adesão humana nos próximos ciclos.

### Assessment — fechamento dos 11 eixos (2026-11-22, append-only)

- Os dois eixos antes **[NV]** foram entregues em 2026-11-22: `auditoria-imutabilidade-flora.md` (AUD-01…17) e `alternativas-premissas-flora.md` (O1–O7/P1–P6/J1–J6). Assessment passa a **11 eixos / 188 decisões**.
- Notas anteriores que diziam "dois eixos não entregues por rate-limit" permanecem como registro histórico; a correção é este acréscimo append-only.
- **[NV] remanescente**: apenas os detalhes marcados nos próprios relatórios (RustFS WORM, restore drill, cotação, idiomas es/fr/de/zh/ja), staging real, CI/deploy e promoção #356.

## Ciclo 110 — piloto de mutation testing (2026-11-22, append-only)

- **Âncora:** `feature.json` → `specs/110-mutation-pilot`; branch `feature/110-mutation-pilot` @ `f12571cf4`; decisão F6 com autorização do SE para usar ferramenta já instalada (`cargo-mutants 27.1.0`, sem instalação nova).
- **Entrega:** piloto em `flora-core/src/models/role.rs` (42 mutantes: 39 caught, 1 missed, 2 unviable); correção de `#!`→`//!` em `workspace_service.rs`; correção de bug real de dedup em `Role::add_permission` (`Some(&perm_str)` → `Some(perm_str.as_str())`) e teste `add_permission_is_idempotent`.
- **Evidência:** `cargo test -p flora-core` 56 passed; mutante focalizado 1/1 caught; fmt/clippy exit 0; gate PASS (10 legs / 77 pisos).
- **[NV]**: aplicação em todo o workspace e job de CI não autorizados.

## Decisão 80/20 — ciclo 111 (2026-11-22, append-only)

- **Critério**: `impacto × confiança × (6−esforço) × (6−risco)`, cada fator 1–5, denominador 625. Ordena a fila; não declara conclusão.
- **F9 (axe-core/WCAG 2.2 AA)**: 4×5×(6−3)×(6−2) = **240/625**. F12 (medir fração determinística) 128/625; F5 (stubs DTU) 36/625.
- **Escolha**: F9 — autorização do SE para instalar dependências de dev já concedida; evidência primária no assessment (FR-06/FR-08), risco contido em job informativo (`e2e-browser` advisory), nenhum required check alterado.
- **Herança**: 0 stashes; worktree órfã `feature/073-state-closure` (heartbeat 19/11) revalidada como mergeada e removida; único PR aberto (#356, `dev→main`) permanece escalado ao SE — competência humana.

## Ciclo 111 — auditoria WCAG 2.2 AA (2026-11-22, append-only)

- **Âncora**: `feature.json` → `specs/111-wcag-axe`; branch `feature/111-wcag-axe` @ `8c47dd637`; F9 ADAPT (240/625).
- **Entrega**: `@axe-core/playwright@4.14.0` + lockfiles; `tests/e2e/accessibility.e2e.ts` em `/tasks` e `/channels` com tags WCAG 2.0/2.1/2.2 A+AA.
- **Evidência**: `bun run check` 4886 arquivos/0 erros; prettier OK; gate PASS (10 legs / 77 pisos). R4 APROVADO PARA CI; R7 registrado.
- **[NV]**: e2e local não concluído (4 timeouts, 12/13 GiB RAM, swap cheio); job advisory `e2e-browser` no CI é a autoridade da varredura.

- **Emenda pós-CI**: varredura report-only integrada ao smoke (sem desativar regras); teste isolado removido por revogar o jti do seed. BUG-111-01/02/03 registrados em `.specify/bugs/wcag-axe-2026-11-22/` para correção de UI em ciclo dedicado.

## Decisão 80/20 — ciclo 112 (2026-11-22, append-only)

- **session_title**: `flora - correcao de violacoes WCAG 2.2 AA (BUG-111)` · **session_id**: `20261122-164000-orch-v42`.
- **Critério**: `impacto × confiança × (6−esforço) × (6−risco)`, fatores 1–5, denominador 625. Ordena a fila; não declara conclusão.
- **Correção BUG-111-01/02/03**: 5×5×(6−3)×(6−2) = **300/625**. Automação de ACR/evidência 192/625; dívidas documentais 128/625.
- **Escolha**: corrigir as três violações reais (R5: `bug.assess → bug.fix → bug.test`), com roteiro de testes e evidência antes do PR. Nenhuma regra axe será relaxada.
- **Fila 0.0**: PR #369 (base `main`, CLEAN) registrado na fila SWE; não mesclado. Gap 0.7: deploy em `main` é manual (`workflow_dispatch`), não automático em push — escalar configuração ao SE.

## Ciclo 112 — correção WCAG (2026-11-22, append-only)

- **Âncora**: `feature.json` → `specs/112-wcag-fixes`; branch `feature/112-wcag-fixes` @ `ce3ce632e`; R5 a partir de `.specify/bugs/wcag-axe-2026-11-22/`.
- **Entrega**: `aria-label` nos botões ícone, contraste de desabilitados (5,84:1 calculado), `<title>Flora</title>`, resumo axe no log do CI.
- **Evidência local**: prettier OK; `bun run check` 4886/0; gate PASS (10 legs / 77 pisos). R4 APROVADO PARA CI; R7 registrado.
- **[NV]**: UI local/staging, modo escuro, CI e ACR pendentes no momento do commit.

## Decisão 80/20 — ciclo 113 (2026-11-22, append-only)

- **session_title**: `flora - fechamento de bugs documentais stale` · **session_id**: `20261122-173900-orch-v42`.
- **Critério**: `impacto × confiança × (6−esforço) × (6−risco)`, fatores 1–5, denominador 625.
- **Fechamento de bugs documentais stale**: 3×5×5×5 = **375/625**. Automação de staging efêmero 144/625 (depende de canal seguro); deploy em `main` exige autorização SE 023 — fora do escopo autônomo.
- **Escolha**: registrar status verificado de D15, OIDC e WCAG-111 nos artefatos de bug, preservando histórico e marcando **[NV]** o que depende de ambiente remoto. Nenhum código/backend alterado.
- **Fila 0.0**: PRs #369 e #371 (base `main`, CLEAN) na fila SWE; não mesclados.

## Ciclo 113 — fechamento documental (2026-11-22, append-only)

- **Âncora**: `feature.json` → `specs/113-bug-status`; branch `feature/113-bug-status` @ `544a075ca`.
- **Entrega**: notas de fechamento para D15 (2 passed), OIDC (rota + 1 passed) e WCAG-111 (PR #370), preservando histórico.
- **Evidência**: gate PASS (10 legs / 77 pisos); nenhum código/gate/required check alterado.
- **[NV]**: produção, IdP externo e staging real.

## Decisão 80/20 — ciclo 114 (2026-11-22, append-only)

- **session_title**: `flora - blindagem WCAG 2.2 AA no e2e-browser e rota /files` · **session_id**: `20261123-020500-orch-v46`.
- **FONTE_FACTORY**: `b1deab1` (`origin/dev`: `05b977f`), consultada somente leitura; gate autoritativo do alvo `python3 scripts/ci/check_gate_integrity.py` PASS (10 legs / 77 pisos; `--remote` OK para `dev`/`main`).
- **Critério**: `impacto × confiança × (6 − esforço) × (6 − risco)`, escalas 1–5, denominador **625**.
  1. **Blindagem WCAG 2.2 AA no `e2e-browser` + correção/auditoria da rota `/files` (114)**: `4 × 5 × (6 − 2) × (6 − 1)` = **400/625** (**escolhido**).
  2. Listagem `GET /api/v1/files?workspace_id=...` e persistência pós-reload (115 candidato): `5 × 5 × (6 − 3) × (6 − 2)` = **300/625**.
  3. F12 medição da fração determinística da esteira: `3 × 4 × (6 − 2) × (6 − 3)` = **144/625**.
  4. Lookup de autoria de mensagens no chat: `4 × 4 × (6 − 4) × (6 − 2)` = **128/625**.
  5. Vitest `--project client` em `ci.yml`: `3 × 4 × (6 − 3) × (6 − 4)` = **72/625**.
  6. Deploy automático em push para `main` (Gap 0.7): bloqueado — exige autorização SE (023).
- **Escolha e venue (0.8)**: elevar `auditAccessibility` de report-only para falha explícita em violações WCAG 2.2 AA, extrair helper puro testável (`a11yAudit.ts`), corrigir 3 defeitos em `/files` e auditar `/files` no smoke — sem alterar required checks nem desabilitar regras axe. Build/E2E completo no GitHub Actions (repo público, Venue #1); local apenas checagens baratas (`check`, `lint`, Vitest `server`, `build`, `check_gate_integrity.py`).
- **Fila 0.0 / Herança**: 0 PRs abertos para `dev/`; PR #371 (`release/112-promotion` → `main`, CLEAN) permanece na fila SWE sem merge/deploy; 0 stashes; `fix/promo-355-conflict` e `INBOX-correcoes-revisao-interagentes-2026-11-21.md` preservados intactos na worktree compartilhada.

## Ciclo 114 — blindagem WCAG 2.2 AA (2026-11-22, append-only)

- **Âncora**: `feature.json` → `specs/114-wcag-ci-guard`; branch `feature/114-wcag-ci-guard` @ `github/dev@b32f7cafe`.
- **Issues R6**: `T-001`→`#373`, `T-002`→`#374`, `T-003`→`#375`, `T-004`→`#376`, `T-005`→`#377`.
- **Entrega**: helper `a11yAudit.ts` + TDD `a11yAudit.test.ts` (3/3); correções `/files` (`FileUpload.svelte` `aria-label` + `text-red-700 dark:text-red-400`, `FilePreview.svelte` `aria-hidden="true"` + `text-blue-700 underline hover:text-blue-800 dark:text-blue-400`, `pt-BR.ts` `'file.selectInput'`); `seed-flow.e2e.ts` exige `expect(findings, summary).toEqual([])` e audita `/files` (Passo 5).
- **Evidência local**: `svelte-check` 0/0; `lint` exit 0; Vitest `server` 15/53; `vite build` exit 0; `check_gate_integrity.py` PASS (10 legs / 77 pisos); `git diff --check` limpo. Contagens `find`: specs 104/556, assessments 102/428, validations 100/106, releases 100/100, bugs 8/26, research 137/148, adr 8.
- **[NV]**: CI remoto (`e2e-browser` e required checks), ACR independente, modo escuro, staging real e produção.

## Decisão 80/20 — ciclo 115 (2026-11-23, append-only)

- **session_title**: `flora - listagem persistida de arquivos por workspace` · **session_id**: `20261123-032000-orch-v46`.
- **FONTE_FACTORY**: `b1deab1` (`origin/dev`: `05b977f`), consultada somente leitura; gate autoritativo do alvo `python3 scripts/ci/check_gate_integrity.py` PASS (10 legs / 77 pisos; `--remote` OK).
- **Critério**: `impacto × confiança × (6 − esforço) × (6 − risco)`, escalas 1–5, denominador **625**.
  1. **`GET /api/v1/files?workspace_id=...` + persistência pós-reload em `/files` (115)**: `5 × 5 × (6 − 2) × (6 − 2)` = **400/625** (**escolhido** — `PgFileRepository::find_by_workspace_id` e `FileService::list_files` já existem em `flora-core`; falta expor a rota escopada por org/workspace e ligá-la à UI).
  2. Lookup de identidade real de autores no chat (116 fila): `4 × 5 × (6 − 3) × (6 − 2)` = **240/625**.
  3. UI de notificações + ocultação de cascas sem backend (`/dms` hardcoded e drawer de IA) (117 fila): `4 × 5 × (6 − 3) × (6 − 2)` = **240/625**.
  4. Alinhamento consistente de tema escuro Tailwind v4 (119 fila): `4 × 5 × (6 − 3) × (6 − 2)` = **240/625**.
  5. UI CRUD de RBAC/papéis (118 fila) e endpoint HTTP para `HitlReceiptPort` (120 fila): `4 × 4 × (6 − 3) × (6 − 2)` = **192/625**.
  6. Promoção em `main` (PR #371), Gap 0.7 auto-deploy, remoção do wildcard Coolify (`ADR-0007`) e ativação de RLS em produção (`ADR-0006`): competência humana / autorização SE.
- **Venue (0.8)**: GitHub Actions (repo público, Venue #1) para `rust-build`, `db-tests` (Postgres 18), `frontend-build` e `e2e-browser`; localmente apenas checagens baratas com `CARGO_TARGET_DIR=/home/luis/development/MDMV/projetos/flora/target` compartilhado.
- **Fila 0.0 / Herança**: 0 PRs abertos para `dev/` (PR #378 mesclado em `07556dd0e`); PR #371 (`release/112-promotion` → `main`, `401d37b64`, `CLEAN`) permanece na fila SWE sem merge/deploy.

## Estado verificado — 2026-11-23 (ciclo 115; append-only)

- **Entrega (`400/625`)**: `GET /api/v1/files?workspace_id=<uuid>[&limit=<n>]` em `flora-api/src/routes/files.rs` (`ensure_member` + `ensure_workspace_in_org`, DTO `FileAttachmentResponse` sem `storage_path`, clamp `1..=100` default `50`, 2 testes unitários); contrato `db_list_files_scoped_to_workspace_and_org` em `flora-tests/src/contract/files.rs` com lockstep `files: 6 -> 7` (78 total) em `check_gate_integrity.py` e `.github/workflows/rust.yml`; UI `/files` com `filesQueryPath`, `FileStore` (`setFiles`/`clear`/prepend dedup + `FileStore.test.ts` 4/4 TDD), `fileStore.clear()` + guarda `loadSeq`, `pt-BR.ts` e Passo 5 E2E verificando `t['files.empty']`.
- **Evidência local (`task-402`)**: `cargo fmt` exit 0; `cargo clippy --workspace --all-targets -- -D warnings` 0 erros; `flora-api files::tests` `2 passed`; `check_gate_integrity.py` PASS (4 required checks, 10 legs / 78 pisos); `git diff --check` limpo; `svelte-check` 0/0; `prettier` + `eslint` exit 0; Vitest `server` `16 passed (16)` / `58 passed (58)`; `vite build` exit 0 (`31.56s`).
- **Contagens (`find`)**: `specs/` 105 dirs (562 arquivos), `.specify/assessments/` 103 (433), `.specify/validations/` 101 (109 pré-`evidence.md`), `.specify/releases/` 101 (101), `.specify/bugs/` 8 (26), `docs/adr/` 8, `docs/research/` 137 na raiz sem `index.md` (+11 em `mdmv-multiagent/` = 148).
- **Briefing (`tenant`) / R4 / R7**: `docs/governance/2026-11-22-115-briefing-compreensao.md`, `docs/governance/2026-11-22-115-files-list-persistence.md`, `validate.md` (`APROVADO PARA CI`), `release.md` (`0.7.16 -> 0.8.0` MINOR), issues `#379`..`#383`. **[NV]**: CI remoto (`db-tests`, `e2e-browser`), ACR independente, modo escuro real e staging/produção.

## Decisão 80/20 — ciclo 116 (2026-11-23, append-only)

- **session_title**: `flora - identidade real de autores no chat` · **session_id**: `20261123-042500-orch-v46`.
- **Critério**: `impacto × confiança × (6 − esforço) × (6 − risco)`, escalas 1–5, denominador **625**.
  1. **Identidade real de autores no chat (`UserRepository::find_by_ids` + DTO + `ChatLayout`) (116)**: `4 × 5 × (6 − 3) × (6 − 2)` = **240/625** (**escolhido** — resolve a lacuna #3 onde `ChatLayout.svelte:130,166` exibe `Usuário <8 chars do UUID>` em vez de nome/e-mail real; usa lote `WHERE id = ANY($1)` após validação de canal/organização, zero N+1 e aditivo para REST + WS).
  2. UI de notificações + ocultação de cascas sem backend (`/dms` hardcoded e drawer de IA) (117 fila): `4 × 5 × (6 − 3) × (6 − 2)` = **240/625**.
  3. Alinhamento consistente de tema escuro Tailwind v4 (`@custom-variant dark`) (118 fila): `4 × 5 × (6 − 3) × (6 − 2)` = **240/625**.
  4. UI CRUD de RBAC/papéis (119 fila) e endpoint HTTP para `HitlReceiptPort` (120 fila): **192/625**.
- **Venue (0.8)**: GitHub Actions (repo público) para `rust-build`, `db-tests` (Postgres 18), `frontend-build` e `e2e-browser`; localmente checagens com `CARGO_TARGET_DIR=/home/luis/development/MDMV/projetos/flora/target`.
- **Fila 0.0 / Herança**: 0 PRs abertos para `dev/` (PR #384 mesclado em `2052ad7f1`); PR #371 (`release/112-promotion` → `main`, `0dd815f88`, `CLEAN`) permanece na fila SWE sem merge/deploy.

## Estado verificado — 2026-11-23 (ciclo 116; append-only)

- **Entrega (`240/625`)**: `UserRepository::find_by_ids` em lote (`WHERE id = ANY($1)`); `resolve_sender_name` (+ 2 testes unitários) e campos aditivos `sender_name` / `sender_avatar_url` em `MessageEventPayload` (`flora-api/src/realtime.rs`), `MessageResponse` (`channels.rs`: `list_messages`, catch-up `after`, `post_message`, `edit_message`, `delete_message`) e `websocket.rs` (best-effort) exclusivamente para `sender_id`s de canais autorizados pela organização; contrato DB `db_messages_include_author_display_name_across_post_list_and_catchup` com lockstep `messaging: 4 -> 5` (total `79`); front-end `chatAuthor.ts` (TDD `chatAuthor.test.ts` 4/4), `models.ts`, `mappers.ts`, `websocket.ts`, `MessageStore.svelte.ts`, `ChatLayout.svelte` (nomes/iniciais reais, `loadSeq`, `aria-label` no composer) e `seed-flow.e2e.ts` Passo 3 verificando `'Alice Admin'` / `'Bob Builder'`.
- **Evidência local (`task-637` + `task-673`)**: `cargo fmt --check` exit `0`; `clippy -D warnings` `0` erros; `cargo test --workspace` passou (`flora-api` `44`, `flora-core` `35+21`, `flora-tests` `36/79 ignored`); `check_gate_integrity.py` PASS (10 legs / 79 pisos); `svelte-check` `0/0`; `prettier`/`eslint` exit `0`; Vitest `server` `17 passed (17)` / `64 passed (64)`; `vite build` `26.46s`.
- **Contagens (`find`)**: `specs/` `106` dirs (`568` arquivos), `.specify/assessments/` `104` (`438`), `.specify/validations/` `102` (`112` pré-`evidence.md`), `.specify/releases/` `102` (`102`), `.specify/bugs/` `8` (`26`), `docs/adr/` `8`, `docs/research/` `137` raiz sem `index.md` (+`11` em `mdmv-multiagent/` = `148`).
- **Briefing (`tenant`) / R4 / R7**: `docs/governance/2026-11-23-116-briefing-compreensao.md`, `docs/governance/2026-11-23-116-chat-author-identity.md`, `validate.md` (`APROVADO PARA CI`), `release.md` (`0.8.0 -> 0.9.0` MINOR), issues `#385`..`#389`. **[NV]**: CI remoto (`db-tests`, `e2e-browser`), ACR independente, WS multi-usuário real em E2E, modo escuro e staging/produção.

## Decisão 80/20 — ciclo 117 (2026-11-23, append-only)

- **session_title**: `flora - central de notificações escopada por organização e navegação honesta` · **session_id**: `20261123-105800-orch-v46`.
- **Critério**: `impacto × confiança × (6 − esforço) × (6 − risco)`, escalas 1–5, denominador **625**.
  1. **Central de notificações escopada por organização + remoção de placeholders (`/dms` e painel fake de IA) (117)**: `4 × 5 × (6 − 3) × (6 − 2)` = **240/625** (**escolhido** — resolve simultaneamente a ausência de UI sobre `GET/POST /api/v1/notifications`, fecha a fronteira multi-tenant `organization_id` com `404` fail-closed cross-org + `POST /read-all` e elimina cascas enganosas do `+layout.svelte`/`dms`).
  2. Alinhamento consistente de tema escuro Tailwind v4 (`@custom-variant dark`) (118 fila): `4 × 5 × (6 − 3) × (6 − 2)` = **240/625**.
  3. UI CRUD de RBAC/papéis (119 fila) e endpoint HTTP para `HitlReceiptPort` (120 fila): **192/625**.
- **Venue (0.8)**: GitHub Actions (repo público) para `rust-build`, `db-tests` (Postgres 18), `frontend-build` e `e2e-browser`; localmente checagens com `CARGO_TARGET_DIR=/home/luis/development/MDMV/projetos/flora/target`.
- **Fila 0.0 / Herança**: 0 PRs abertos para `dev/` (PR #390 mesclado em `0cc41336f`); PR #371 (`release/112-promotion` → `main`, `138da0613`, `CLEAN`) permanece na fila SWE sem merge/deploy; worktree órfã `/tmp/flora-wt-117-notifications-ui` herdada e issues `#391`..`#395` preservadas.

## Estado verificado — 2026-11-23 (ciclo 117; append-only)

- **Entrega (`240/625`)**: métodos `find_unread_by_user_and_organization`, `find_by_user_and_organization` e `mark_all_as_read_in_organization` em `NotificationRepository`/`PgNotificationRepository`; `ensure_member`, escopo org, `target_url` opcional em `NotificationResponse`, `404` fail-closed cross-org e `POST /api/v1/notifications/read-all` em `flora-api/src/routes/notifications.rs` (+ `notifications::tests` `2/2`); contrato `db_notifications_org_scoped_target_url_and_read_all` com lockstep `notifications: 5 -> 6` (total `80`); TDD frontend `RED → GREEN` (`notifications.test.ts` `4/4`, `mappers.test.ts` `4/4`), `NotificationStore.svelte.ts`, `utils/notifications.ts`, rota `/notifications`, badge reativo no `+layout.svelte`, remoção do link `/dms` e drawer de IA, `/dms` honesto e Passos 6 e 7 em `seed-flow.e2e.ts`.
- **Evidência local e CI (`task-199`, `task-222`, `task-331`, `task-496`, `45174768424`, `45174768337`, ACR `dfa9e102`)**: `cargo fmt --check` exit `0`; `clippy -D warnings` `0` erros; `cargo test --workspace` passou (`flora-api` `46`, `flora-core` `35+21`, `flora-tests` `36/80 ignored`); `check_gate_integrity.py` PASS (10 legs / 80 pisos); `svelte-check` `0/0`; `prettier`/`eslint` exit `0`; Vitest `server` `18 passed (18)` / `71 passed (71)`; `vite build` `25.33s`; CI remoto `db-tests` `80/80` (`notifications: 6/6`), `e2e-browser` `4 passed` + WCAG `sem achados`, ACR `APROVADO`.
- **Contagens (`find`)**: `specs/` `107` dirs (`573` arquivos), `.specify/assessments/` `105` (`443`), `.specify/validations/` `103` (`116` com `evidence.md`), `.specify/releases/` `103` (`103`), `.specify/bugs/` `8` (`26`), `docs/adr/` `8`, `docs/research/` `137` raiz sem `index.md` (+`11` em `mdmv-multiagent/` = `148`).
- **Briefing (`tenant`) / R4 / R7**: `docs/governance/2026-11-23-117-briefing-compreensao.md`, `docs/governance/2026-11-23-117-notifications-ui-and-honest-navigation.md`, `validate.md` (`APROVADO com ressalva [NV]`), `evidence.md`, `release.md` (`0.9.0 -> 0.10.0` MINOR), issues `#391`..`#395`, PR `#396`. **[NV]**: tema escuro real e staging/produção externos.

## Decisão 80/20 — ciclo 118 (2026-11-23, append-only)

- **session_title**: `flora - servidor IdP OIDC HTTP mock e endurecimento do callback` · **session_id**: `20261123-171500-orch-v49` · **FONTE_FACTORY**: `b1deab1`.
- **Fila 0.0 / Herança**: `0` PRs abertos para `dev/`; PR `#371` (`release/112-promotion` → `main`, `1afc958c8`, `CLEAN` / ACR `APROVADO` `58119473`) na fila SWE sem merge/deploy; branch remota obsoleta `feature/117-notifications-ui-and-honest-navigation` removida após confirmação de ancestralidade em `github/dev@2ef8fd97e`; checkout raiz (`fix/promo-355-conflict`) e worktree `speckit-1.4.3-upgrade` preservados intactos.
- **Resumo do `backlog_de_fechamento`**:
  - `BF-01` (**este ciclo**, bloqueio: implementação): substituir stubs de `flora-tests/src/integration/registration.rs` por servidor IdP OIDC HTTP mock real exercitando troca completa `POST /oauth/v2/token` PKCE S256 → Discovery → JWKS (`Ed25519`/`OKP`) → `verify_id_token` → PostgreSQL `users` + `sessions` no `GET /api/v1/auth/callback`, além de endurecer rejeição de conta desativada e colisão cross-subject (`oidc_subject` distinto para mesmo `email`).
  - `BF-02` (fila): UI CRUD de RBAC/papéis e convites (`/users/invite`).
  - `BF-03` (fila): endpoint HTTP consumidor para `HitlReceiptAdapter`.
  - `BF-04` (fila): seletor interativo de tema escuro em `/settings`.
  - `BF-05` (autorização/fase futura): ativação de RLS multi-tenant em runtime (`ADR-0005` / `ADR-0006`).
  - `BF-06` (operação): expiração de `FLORA_BOOTSTRAP__ADMIN_EMAIL=*` em `2026-11-29T23:59:59Z` (`ADR-0007`).
- **Critério e Ranqueamento (Prompt v4.9)**: `impacto × confiança × fechamento × (6 − esforço) × (6 − risco)`, escalas 1–5, denominador **3125**:
  1. **Servidor IdP OIDC HTTP mock + endurecimento de conta no `/auth/callback` (`118-oidc-callback-mock-idp-exchange`, `IMPLEMENTAÇÃO`/`CORREÇÃO`)**: `5 × 5 × 5 × (6 − 2) × (6 − 2)` = **2000/3125** (**escolhido** — fecha `BF-01`, elimina os últimos placeholders OIDC em `registration.rs`, valida fim a fim o fluxo crítico `auth` via HTTP real contra `MockOidcIdpServer` + PostgreSQL 18 e bloqueia takeover por colisão de `oidc_subject`/conta desativada).
  2. UI de administração RBAC (`BF-02`): `4 × 4 × 4 × (6 − 4) × (6 − 3)` = **384/3125**.
  3. Endpoint HTTP para `HitlReceiptAdapter` (`BF-03`): `3 × 4 × 3 × (6 − 3) × (6 − 2)` = **432/3125**.
- **Definição de Conclusão (DoD — Bloco 0.9 / Bloco 5)**:
  - *Comportamento final*: helper `exchange_code_and_verify_id_token` em `flora-api/src/oidc.rs`, bloqueio `401 Unauthorized` em `callback` para conta `is_active = false` ou `email` vinculado a `oidc_subject` distinto, servidor HTTP local `MockOidcIdpServer` em `flora-tests/src/oidc_mock.rs` (Discovery, JWKS Ed25519, `POST /oauth/v2/token` PKCE S256), substituição real dos testes em `registration.rs` e `2` novos contratos DB `db_oidc_callback_*` em `flora-tests/src/contract/auth.rs` com trava lockstep `auth: 23 -> 25` (`82` total).
  - *Consumidores*: rotas de autenticação `/api/v1/auth/{login,callback}` (`flora-api`) e suíte de regressão/CI (`flora-tests` / job `db-tests`).
  - *Comandos que provam*: `cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo deny check bans licenses sources && cargo test --workspace && python3 scripts/ci/check_gate_integrity.py && cargo test -p flora-tests contract::auth::db_ -- --ignored --test-threads=1`.
  - *Fechamento*: `BF-01` passa a `fechado`.
- **Venue (0.8)**: GitHub Actions (repo público) para `rust-build`, `db-tests` (Postgres 18), `frontend-build`, `e2e-browser` e `dependency-review`; checks locais com `CARGO_TARGET_DIR=/home/luis/development/MDMV/projetos/flora/target` e Postgres 18.7 em `127.0.0.1:15433`.

## Estado verificado — 2026-11-23 (ciclo 118; append-only)

- **Entrega (`2000/3125`, `BF-01 -> fechado`)**: `VerifiedOidcIdentity` + `exchange_code_and_verify_id_token` em `flora-api/src/oidc.rs` (`verify_id_token` `EdDSA` + rejeição `oct` + bloqueio `http://` não-local), endurecimento `401 Unauthorized` para conta `is_active = false` e colisão cross-subject em `flora-api/src/routes/auth.rs`, servidor local `MockOidcIdpServer` (`Ed25519` + PKCE `S256`) em `flora-tests/src/oidc_mock.rs`, substituição integral de `registration.rs` e `2` contratos DB `db_oidc_callback_*` em `flora-tests/src/contract/auth.rs` com trava lockstep `auth: 23 -> 25` (`82` pisos).
- **Evidência local (`task-1190`)**: `cargo fmt` exit `0`; `cargo clippy --workspace --all-targets -- -D warnings` `0` erros; `cargo deny check bans licenses sources` (`bans ok, licenses ok, sources ok`); `cargo test --workspace` (`flora-api` `48`, `flora-core` `35+21`, `flora-tests` `36/82 ignored`); `contract::auth::db_` **`25 passed; 0 failed`** (`55.34s` em Postgres 18.7); `check_gate_integrity.py` **`gate-integrity: PASS`** (`82` pisos).
- **Contagens (`find`)**: `specs/` `108` dirs (`578` arquivos), `.specify/assessments/` `106` (`448`), `.specify/validations/` `104` (`119`), `.specify/releases/` `104` (`104`), `.specify/bugs/` `8` (`26`), `docs/adr/` `8`, `docs/research/` `137` na raiz sem `index.md` (+`11` em `mdmv-multiagent/` = `148`).
- **Briefing (`auth`) / R4 / R7**: `docs/governance/2026-11-23-118-briefing-compreensao.md`, `docs/governance/2026-11-23-118-oidc-callback-mock-idp-exchange.md`, `validate.md` (`APROVADO com ressalva [NV]`), `evidence.md`, `release.md` (`0.10.0 -> 0.10.1` PATCH), `converge.md`, issues `#399`..`#402`. **[NV]**: CI remoto do PR 118, ACR independente, instância Zitadel externa real e deploy/produção.


### Adendo Rodada 2 — Remediação ACR PR #403 (`task-1323`, 2026-11-23, append-only)

- **Achados endereçados (`72547119`)**: exigência de `email_verified == Some(true)` em `IdTokenClaims` / `exchange_code_and_verify_id_token`, método atômico `UserRepository::set_oidc_subject_if_absent` (`flora-core/src/{traits/repository.rs,repositories/user_repository.rs}`) vinculando contas locais sem `oidc_subject` (`NULL`) apenas uma vez enquanto ativas, `oidc_http_client()` (`Policy::none()` + timeouts `5s`/`10s`), validação do `issuer` no Discovery, `validate_jwks_uri` estrita (`url::Host`, bloqueando `http://localhost.evil.com` e userinfo), sanitização de mensagens `Error::OidcProvider`, remoção da aresta `base64` não usada de `flora-tests` no `Cargo.lock` e ampliação dos testes em `oidc.rs` (`9/9`), `registration.rs` (`email_verified=false`, `exp=-3600s`, `http://localhost.evil.com/keys`) e `contract/auth.rs` (vinculação atômica + rejeição hijack `401`).
- **Evidência local (`task-1323`)**: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo deny check bans licenses sources` (`bans ok, licenses ok, sources ok`), `cargo test --workspace` (`flora-api` `50 passed`, `flora-core` `35+21`, `flora-tests` `36 passed; 82 ignored`), `check_gate_integrity.py` PASS (`82` total) e `contract::auth::db_` **`25 passed; 0 failed`** (`77.95s` em Postgres 18.7). **[NV]**: ACR Rodada 2, CI remoto pós-remediação e Zitadel externo real.


## Sessão: flora - UI CRUD de administração de papéis RBAC em /settings (ciclo 119, append-only)

- **Identidade e baseline (`2026-11-24`, Bloco 0.c / Bloco 5)**:
  - `session_title`: `flora - UI CRUD de administração de papéis RBAC em /settings` · `session_id`: `20261123-210500-orch-v49`
  - Branch: `feature/119-rbac-roles-admin-ui` · Worktree: `.specify/queue/worktrees/119-rbac-roles-admin-ui` · Baseline `github/dev`: `42c38bf52`
  - Escolha 80/20 (`1280/3125`, `IMPLEMENTAÇÃO`): fechar a lacuna CRUD de administração de papéis RBAC (`/api/v1/roles`) de `BF-02` em `/settings`, com DoD verificável em Vitest + Chromium Playwright real + WCAG 2.2 AA (`#405`–`#408`).
- **Entrega (`FR-001`..`FR-004`, SemVer MINOR `0.10.1 -> 0.11.0`)**:
  - `apps/frontend/src/lib/types/models.ts`, `src/lib/utils/roles.ts` (`ROLE_PERMISSION_OPTIONS` com 27 permissões canônicas sem `*`, normalização e validação), `src/lib/api/roles.ts` (`GET/POST/PATCH/DELETE /api/v1/roles`), `src/lib/state/RoleStore.svelte.ts` (`syncContext` + `loadSequence` + `pendingLoad`) e `tests/unit/roles.test.ts` (`9` casos).
  - `apps/frontend/src/lib/components/rbac/RoleManager.svelte`, `src/routes/(app)/settings/+page.svelte`, `src/lib/i18n/pt-BR.ts` (papéis nativos somente leitura com badge `Nativo`, CRUD completo em personalizados, proteção anti-loop em `$effect` e mapeamento `403`/`409` em `pt-BR`).
  - `apps/frontend/src/routes/layout.css`: ajuste de `:root` `--primary` e `--ring` para `152 76% 25%` (mantendo `.dark` inalterado), elevando o contraste no tema claro de `2.72:1` para `5.85:1` (WCAG 2.2 AA).
  - `apps/frontend/tests/e2e/seed-flow.e2e.ts` (Passo 9): cobertura em `.dark` e claro com `page.reload()`, `POST 201`, `PATCH 200`, `DELETE 204` e capturas `18-settings-roles-dark.png` / `19-settings-roles-light.png`.
- **Evidência local (`[EV]`, `task-1679`, `task-1692`)**:
  - `bun run check`: `svelte-check found 0 errors and 0 warnings`; `bun run lint`: `prettier --check . && eslint .` exit `0`.
  - `bun run test:unit -- --run --project server`: `Test Files 19 passed (19)`, `Tests 80 passed (80)` (incl. `9/9` em `roles.test.ts`).
  - `VITE_API_URL=http://127.0.0.1:3000 bun run build`: `✓ built in 15.92s`, exit `0`.
  - `python3 scripts/ci/check_gate_integrity.py && python3 scripts/ci/check_deploy_workflows.py && python3 scripts/ci/check_deploy_workflows.py --self-test`: `gate-integrity: PASS` (`82` pisos DB intactos), `deploy-workflows: PASS`, `deploy-workflow-self-test: PASS`.
  - `bun run test:e2e` (Chromium + `flora-api` + `vite preview` + Postgres 18.7 `127.0.0.1:15433`): **`4 passed (59.9s)`** e **`14/14` auditorias WCAG 2.2 AA: `sem achados`**; capturas em <https://gist.github.com/lfgranja/6cef0d5c451c7050df6fa80aa2489468>.
- **Contagens (`find`)**: `specs/` `109` dirs (`583` arquivos), `.specify/assessments/` `107` (`453`), `.specify/validations/` `105` (`122`), `.specify/releases/` `105` (`105`), `.specify/bugs/` `8` (`26`), `docs/adr/` `8`, `docs/research/` `137` na raiz sem `index.md` (+`11` em `mdmv-multiagent/` = `148`).
- **Briefing (`auth`/`rbac`) / R4 / R7**: `docs/governance/2026-11-23-119-briefing-compreensao.md`, `docs/governance/2026-11-23-119-rbac-roles-admin-ui.md`, `validate.md` (`APROVADO com ressalva [NV]`), `evidence.md`, `release.md` (`0.11.0`), `converge.md`, issues `#405`..`#408`. **[NV]**: CI remoto do PR em `dev`, ACR independente (`research`, `pro`), PR de promoção `dev -> main` e deploy manual em staging/produção via Coolify (`workflow_dispatch`).


## Sessão: flora - endpoint HTTP RBAC para emissão de recibo HITL (POST /api/v1/hitl/receipts) (ciclo 120, append-only)

- **Identidade e baseline (`2026-11-24`, Bloco 0.c / Bloco 5)**:
  - `session_title`: `flora - endpoint HTTP RBAC para emissão de recibo HITL (POST /api/v1/hitl/receipts)` · `session_id`: `20261124-071000-orch-v49`
  - Branch: `feature/120-hitl-receipt-http-endpoint` · Worktree: `.specify/queue/worktrees/120-hitl-receipt-http-endpoint` · Baseline `github/dev`: `e47983874`
  - Escolha 80/20 (`2000/3125`, `IMPLEMENTAÇÃO`, **`BF-03 -> fechado`**): expor endpoint HTTP RBAC (`Permission::OrgAdmin`) `POST /api/v1/hitl/receipts` sobre `HitlReceiptAdapter` / `HitlReceiptPort` (`#411`–`#413`).
- **Entrega (`FR-001`..`FR-004`, SemVer MINOR `0.11.0 -> 0.12.0`)**:
  - `flora-core/src/error.rs`: `Error::ServiceUnavailable(_)` destacado para HTTP `503 SERVICE_UNAVAILABLE` sanitizado (`{"error":"service_unavailable","message":"Service temporarily unavailable"}`) + teste unitário `service_unavailable_returns_sanitized_503_without_internal_detail`.
  - `flora-api/src/routes/hitl.rs` & `flora-api/src/routes/mod.rs`: rota `/api/v1/hitl/receipts` com `EmitHitlReceiptRequest` (`#[serde(deny_unknown_fields)]`), `can_emit_hitl_receipt`, `build_decision` (`operator_id` exclusivo da sessão autenticada), `require_hitl_operator`, ordenação `validate_decision` (`422`) antes de `Error::Configuration` → `Error::ServiceUnavailable` (`503` sem vazar `FLORA_HITL__HMAC_SECRET`), log sanitizado e `3` testes unitários.
  - `flora-tests/src/contract/{mod.rs,hitl.rs}` + lockstep `scripts/ci/check_gate_integrity.py` & `.github/workflows/rust.yml`: perna `hitl: 3` (`82 -> 85` pisos DB).
- **Evidência local (`[EV]`, `task-1870`, `task-1883`)**:
  - `TDD RED` (`task-1870`): `0 passed; 3 failed` (`404 Not Found: null`) antes de montar `/api/v1/hitl/receipts`.
  - `cargo fmt --all -- --check`: exit `0`; `cargo clippy --workspace --all-targets -- -D warnings`: `0` erros.
  - `cargo deny check bans licenses sources`: `bans ok, licenses ok, sources ok`.
  - `cargo test --workspace`: `flora-api` `53 passed` (incl. `3/3` em `routes::hitl::tests`), `flora-core` `36 + 21 passed`, `flora-tests` `36 passed; 85 ignored`.
  - `python3 scripts/ci/check_gate_integrity.py && python3 scripts/ci/check_deploy_workflows.py && python3 scripts/ci/check_deploy_workflows.py --self-test`: `gate-integrity: PASS` (`all 11 db contract floors intact (85 total)`), `deploy-workflows: PASS`, `deploy-workflow-self-test: PASS`.
  - `cargo test -p flora-tests contract::hitl::db::db_ -- --ignored --test-threads=1` (PG 18.7 `127.0.0.1:15433`): **`3 passed; 0 failed`** (`1.11s`).
- **Contagens (`find`)**: `specs/` `110` dirs (`588` arquivos), `.specify/assessments/` `108` (`458`), `.specify/validations/` `106` (`125`), `.specify/releases/` `106` (`106`), `.specify/bugs/` `8` (`26`), `docs/adr/` `8`, `docs/research/` `137` na raiz sem `index.md` (+`11` em `mdmv-multiagent/` = `148`).
- **Briefing (`auth / rbac / hitl`) / R4 / R7**: `docs/governance/2026-11-24-120-briefing-compreensao.md`, `docs/governance/2026-11-24-120-hitl-receipt-http-endpoint.md`, `validate.md` (`APROVADO com ressalva [NV]`), `evidence.md`, `release.md` (`0.12.0`), `converge.md`, issues `#411`–`#413`. **[NV]**: CI remoto do PR em `dev`, ACR independente (`research`, `pro`), promoção `dev -> main` e deploy manual no Coolify (`workflow_dispatch`).


## Sessão: flora - seletor interativo de tema claro/escuro em /settings e contraste destrutivo WCAG (ciclo 121, append-only)

- **Identidade e baseline (`2026-11-24`, Bloco 0.c / Bloco 5)**:
  - `session_title`: `flora - seletor interativo de tema claro/escuro em /settings e contraste destrutivo WCAG` · `session_id`: `20261124-075500-orch-v49`
  - Branch: `feature/121-settings-theme-selector` · Worktree: `.specify/queue/worktrees/121-settings-theme-selector` · Baseline `github/dev`: `2ff91e229`
  - Escolha 80/20 (`1500/3125`, `IMPLEMENTAÇÃO` + `CORREÇÃO`, **`BF-04 -> fechado`**): seletor interativo de tema claro/escuro em `/settings`, correção WCAG `:root --destructive` e polimento `RoleManager` (`#415`–`#418`).
- **Entrega (`FR-001`..`FR-004`, SemVer MINOR `0.12.0 -> 0.13.0`)**:
  - `apps/frontend/src/lib/utils/theme.ts` & `src/lib/state/ThemeStore.svelte.ts`: utilitários puros injetáveis (`flora.theme`, `parseThemePreference`, `resolveInitialTheme`, `syncThemeClass`, `applyThemePreference`) + store Svelte 5 Runes + `4` testes TDD (`tests/unit/theme.test.ts`).
  - `apps/frontend/src/lib/components/settings/ThemeSelector.svelte`, `src/lib/i18n/pt-BR.ts` & `src/routes/(app)/settings/+page.svelte`: card `Aparência` (`Claro` / `Escuro`, `aria-pressed`, `role="group"`, `aria-live="polite"`).
  - `apps/frontend/src/routes/layout.css` & `src/lib/components/rbac/RoleManager.svelte`: `:root --destructive` ajustado para `0 84.2% 40%` (mantendo `.dark`); `cancelEditing()` limpa `errorMessage` e `$effect` limpa `errorMessage`/`successMessage` ao trocar ou limpar contexto.
  - `apps/frontend/tests/e2e/seed-flow.e2e.ts`: Passo 9 clicando nos botões `Claro`/`Escuro` e validando persistência pós-`page.reload()` + Gist `62253fe7a30a00b665e8277ae7b719cf`.
- **Evidência local (`[EV]`, `task-2015`, `task-2049`, `task-2063`)**:
  - `TDD RED` (`task-2015`): `Cannot find module '$lib/state/ThemeStore.svelte'` (exit `1`) → GREEN (`task-2049`): `bun run check` (`0 errors and 0 warnings`), `bun run lint` (`exit 0`), Vitest `server` (`20/20` arquivos, `84/84` testes), `vite build` (`1m 2s`, exit `0`), `check_gate_integrity.py` (`PASS`, `85` pisos), `check_deploy_workflows.py` + `--self-test` (`PASS`), e `bun run test:e2e` (**`4 passed (1.4m)`**, **`14/14` WCAG 2.2 AA: `sem achados`**).
- **Contagens (`find`)**: `specs/` `111` dirs (`593` arquivos), `.specify/assessments/` `109` (`463`), `.specify/validations/` `107` (`128`), `.specify/releases/` `107` (`107`), `.specify/bugs/` `8` (`26`), `docs/adr/` `8`, `docs/research/` `137` na raiz sem `index.md` (+`11` em `mdmv-multiagent/` = `148`).
- **Governança / R4 / R7**: `docs/governance/2026-11-24-121-settings-theme-selector.md`, `validate.md` (`APROVADO com ressalva [NV]`), `evidence.md`, `release.md` (`0.13.0`), `converge.md`, issues `#415`–`#418`. **[NV]**: CI remoto do PR em `dev`, ACR independente (`research`, `pro`), promoção `dev -> main` e deploy manual no Coolify (`workflow_dispatch`).


## Sessão: flora - gestão de membros e atribuição/revogação de papéis RBAC em /settings (ciclo 122, append-only)

- **Identidade e baseline (`2026-11-24`, Bloco 0.c / Bloco 5)**:
  - `session_title`: `flora - gestão de membros e atribuição/revogação de papéis RBAC em /settings` · `session_id`: `20261124-084600-orch-v49`
  - Branch: `feature/122-org-members-rbac-management` · Worktree: `.specify/queue/worktrees/122-org-members-rbac-management` · Baseline `github/dev`: `8f984adb7` · `FONTE_FACTORY`: `b1deab1`
  - Escolha 80/20 (`IMPLEMENTAÇÃO` + `CORREÇÃO`, **`BF-02 -> fechado`** — conclui todos os itens acionáveis `BF-01`..`BF-04` do `backlog_de_fechamento`; permanecem apenas itens bloqueados externamente `BF-05` RLS runtime e `BF-06` expiração operacional `2026-11-29T23:59:59Z`).
- **Entrega (`FR-001`..`FR-004`, SemVer MINOR `0.13.0 -> 0.14.0`)**:
  - `flora-core/src/traits/repository.rs` & `repositories/membership_repository.rs`: `update_role(user_id, organization_id, role_id)` atômico preservando `joined_at` e `metadata`.
  - `flora-api/src/routes/rbac.rs`: `GET/POST /api/v1/roles/members`, hardening de `assign_role`/`revoke_role` contra auto-rebaixamento/auto-revogação (`403`) e divergência de papel (`409`), `#[serde(deny_unknown_fields)]` e `2` testes unitários; `flora-tests/src/contract/rbac.rs` (`+2` contratos PG 18) + lockstep `rbac: 3 -> 5` (`85 -> 87`) em `check_gate_integrity.py` e `.github/workflows/rust.yml`.
  - `apps/frontend`: `OrganizationMemberItem` (`models.ts`), `utils/members.ts`, `api/roles.ts` (`encodeURIComponent(roleId)` + endpoints de membros), `MemberStore.svelte.ts` (Runes), `MemberManager.svelte` + `pt-BR.ts` em `/settings`, `tests/unit/members.test.ts` (`5/5` TDD) e Passo 10 E2E em `seed-flow.e2e.ts` + Gist `2458075a6526da72fd23bd43cf9f2fda`.
- **Evidência local (`[EV]`, `task-2207`, `task-2234`, `task-2283`, `task-2315`, `task-2376`)**:
  - Rust: `TDD RED` (`0/2`) → GREEN: `fmt`, `clippy --all-targets -- -D warnings`, `cargo deny` (`bans ok, licenses ok, sources ok`), `cargo test --workspace` (`flora-api` `55/55`, `flora-core` `36+21`, `flora-tests` `36/87`), `contract::rbac::db::db_` **`5/5`**, `check_gate_integrity.py` (`PASS`, **`87` pisos**), `check_deploy_workflows.py` + `--self-test` (`PASS`).
  - Frontend & E2E: `TDD RED` (`exit 1`) → `bun run check` (`0/0`), `bun run lint` (`exit 0`), Vitest `server` (`21/21` / `89/89`), `vite build` (`1m 20s`), Playwright E2E Chromium + `flora-api` recompilado + PG 18.7 (**`4 passed (37.5s)`**, **`15/15` auditorias WCAG 2.2 AA: `sem achados`**).
- **Contagens (`find`)**: `specs/` `112` dirs (`598` arquivos), `.specify/assessments/` `110` (`468`), `.specify/validations/` `108` (`131`), `.specify/releases/` `108` (`108`), `.specify/bugs/` `8` (`26`), `docs/adr/` `8`, `docs/research/` `137` na raiz sem `index.md` (+`11` em `mdmv-multiagent/` = `148`).
- **Briefing (`auth`/`rbac`) / R4 / R7**: `docs/governance/2026-11-24-122-briefing-compreensao.md`, `docs/governance/2026-11-24-122-org-members-rbac-management.md`, `validate.md` (`APROVADO com ressalva [NV]`), `evidence.md`, `release.md` (`0.14.0`), `converge.md`, issues `#420`–`#423`. **[NV]**: CI remoto do PR em `dev`, ACR independente (`research`, `pro`), promoção `dev -> main` e deploy manual no Coolify (`workflow_dispatch`).
- **Remediação ACR Rodada 1 (`#424`, 2026-11-24T20:35Z, append-only)**:
  - ACR `6cb4c881` (`REPROVADO`, `1H/1M/4L`) remediado localmente: `MembershipRepository::delete_with_role` atômico + `SessionRepository::revoke_for_user_and_organization` em `revoke_role`, checagem explícita de membership em `flora-api/src/routes/search.rs`, `validate_member_email` com `Error::Validation` (`422`), expansão de contrato DB em `flora-tests/src/contract/rbac.rs` (`401` pós-revogação, `422`, `404` inativo/cross-org) e correções em `MemberManager.svelte` + `pt-BR.ts` (`members.roleConflict`, selo `Você` exato, `roleStore.syncContext`, reset de `addRoleId`, `novalidate`) + asserções E2E.
  - Revalidação local `[EV]` pós-edição: `fmt/clippy/deny/test --workspace` (`55/55`, `36+21`, `36/87`), `contract::rbac::db` **`5/5`**, `contract::search::db` **`8/8`**, `check_gate_integrity.py` (`87` pisos), frontend `check/lint/89 testes/build` e `test:e2e` (**`4 passed (1.9m)`**, **`15/15` WCAG 2.2 AA `sem achados`**). PR `#424` re-submetido para CI remoto + ACR Rodada 2 (`[NV]` até conclusão).

## Sessão: flora - avaliação de ferramentas auto-evolutivas (Sanderson NDC 2026; append-only)

- **Identidade e baseline**: `session_title` = `flora - avaliacao self-evolving dev tools (Sanderson NDC 2026)`; `session_id` = `orch-20261124T210500Z-sanderson`; branch `assessment/avaliacao-selfevolving-tools-flora`; worktree `.specify/queue/worktrees/sanderson-selfevolve-20261124`; base `github/dev@0ef79ec60` (`origin`/Forgejo defasado em `1910d1c7d`). `FONTE_FACTORY` = aparato de assesses e prompt 80/20, não autoridade.
- **Decisão 80/20**: nenhum candidato elegante. Filtro do Bloco 5 (`impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`) não produz `fechamento > 0` para P01–P34: o gap BUG-111-01/02/03 foi fechado em `6288a8569` `[EV]`; os demais são já cobertos, documentais ou dependem de churn/dependência proibida. Escalonamento ao SWE é o desfecho, sem abrir ciclo de implementação artificial (0.9).
- **Entrega**: 5 artefatos em `.specify/assessments/avaliacao-harness-sanderson-flora/`, brief em `docs/research/2026-11-24-sanderson-selfevolving-tools.md`, espelho em `docs/governance/2026-11-25-avaliacao-harness-sanderson-flora.md`, roteiro e evidência em `.specify/validations/avaliacao-harness-sanderson-flora/`. 34 vereditos: ADOPT 5, ADAPT 10, DEFER 9, AVOID 6, REJECT 4.
- **Evidência local ([EV])**: verificação determinística em 2026-11-25T01:00:21Z — `intake-structure: OK`; `decision-rows=34 invalid=0`; `verdict-go=True`; `research-urls=90`; `git diff --check` RC 0. Contagens: specs 112, assessments 111, validations 109, releases 108, bugs 8, docs/research 138 na raiz/150 total.
- **[NV]**: gate remoto/CI, ACR independente, PR #410 (`dev→main`), deploy, promoção e eficácia das advertências de segurança em produção. Nenhum merge de `main`, auto-merge, force-push, alteração de proteção, credencial ou instalação de skill. Worktrees e arquivos sujos alheios intactos.

### Suplemento — gate e ACR (2026-11-25T01:24Z, append-only)

- `[EV]` gate local: 1ª execução FAIL por `/tmp` 100%, 2ª com `TMPDIR` em diretório gitignored **PASS** (`87` pisos, `GATE_RC=0`, 01:10:15Z→01:23:42Z). CI remoto do PR permanece **[NV]**.
- ACR independente: `changes_requested` (1 HIGH/1 MEDIUM/1 LOW), todos corrigidos antes do commit: saídas reais do gate e do PR #410 em `evidence.md`, escopo de escrita esclarecido em `decision.md`, snapshot final de status atualizado. Nenhum merge, deploy, auto-merge ou force-push.

## Sessão: flora - backfill de intake de 13 assessments (append-only)

- **Identidade e baseline**: `session_id` = `orch-20261125T014500Z-assess-intake`; branch `assessment/assess-intake-backfill-20261125`; worktree `.specify/queue/worktrees/assess-intake-backfill-20261125`; base `github/dev@7ac614425`.
- **Entrega**: 13 `intake.md` criados em `.specify/assessments/{040,041,042,086..095}-*/`, todos validados (`INTAKE_BACKFILL_OK 13/13`), sem alterar `decision.md`, specs, gate, CI ou código.
- **Evidência local ([EV])**: paths não-symlink dentro do repo, 13 arquivos com estrutura SpecKit completa e 5–7 incógnitas por intake, `git diff --check` RC 0.
- **[NV]**: gate/CI remoto, ACR e merge até observação ao vivo. Nenhum merge de `main`, deploy, auto-merge, force-push ou toque em trabalho alheio.

### Suplemento — gate (2026-11-25T02:01Z, append-only)

- `[EV]` `python3 scripts/ci/check_gate_integrity.py` PASS (`87` pisos, `GATE_RC=0`) na worktree `assess-intake-backfill-20261125`, com `TMPDIR` gravável. CI remoto e merge permanecem **[NV]** neste ponto.

## Sessão: flora - backfill/regularização de research (append-only)

- **Identidade e baseline**: `session_id` = `orch-20261125T022000Z-assess-research`; branch `assessment/assess-research-backfill-20261125`; worktree `.specify/queue/worktrees/assess-research-backfill-20261125`; base `github/dev@e88dc8e4d`.
- **Entrega**: 13 `research.md` novos (`040`/`041`/`042`/`086`–`095`) e 5 regularizados (`107`–`110`, `113`) no formato canônico de 8 seções; nenhum veredito, intake, spec, gate, CI ou código alterado.
- **Evidência local ([EV])**: 18/18 com Slug exato, 7–13 fontes, `Evidence Against` e `[NEEDS CLARIFICATION:]`; paths não-symlink; `git diff --check` RC 0.
- **[NV]**: gate/CI remoto, ACR e merge até observação ao vivo; nenhum merge de `main`, deploy, auto-merge, force-push ou toque em trabalho alheio.

### Suplemento — gate (2026-11-25T02:29Z, append-only)

- `[EV]` `python3 scripts/ci/check_gate_integrity.py` PASS (`87` pisos, `GATE_RC=0`) na worktree `assess-research-backfill-20261125`, com `TMPDIR` gravável. CI remoto e merge permanecem **[NV]** neste ponto.

## Sessão: flora - backfill/regularização de problem definition (append-only)

- **Identidade e baseline**: `session_id` = `orch-20261125T025000Z-assess-define`; branch `assessment/assess-define-backfill-20261125`; worktree `.specify/queue/worktrees/assess-define-backfill-20261125`; base `github/dev@df75b1bcd`.
- **Entrega**: 42 `problem.md` no formato canônico — 30 novos, 5 reescritos (`010`, `020`–`023`), 7 novos ao lado de `define.md` fino (`107`–`113`). Nenhum veredito/intake/research/spec/gate/CI/código alterado.
- **Evidência local ([EV])**: 42/42 com Slug exato, 8 seções, Users/Stakeholders, métricas com baseline, Cost of Inaction e `[NEEDS CLARIFICATION:]`; paths não-symlink; `git diff --check` RC 0.
- **[NV]**: gate/CI remoto, ACR e merge até observação ao vivo; nenhum merge de `main`, deploy, auto-merge, force-push ou toque em trabalho alheio.

### Suplemento — gate (2026-11-25T03:33Z, append-only)

- `[EV]` gate local: FAIL→FAIL→PASS. Causas ambientais: SIGABRT em `aws-lc-sys` (memória/swap) e ENOSPC em `chrono-tz` (btrfs metadata); após `cargo clean` no target próprio e `CARGO_BUILD_JOBS=2`, `gate-integrity: PASS` (`87` pisos, `GATE_RC=0`, 03:18:11Z→03:32:52Z). Sem código/gate/CI alterados; CI remoto observado via PR #428.

## Sessão: flora - backfill/regularização de concept (append-only)

- **Identidade e baseline**: `session_id` = `orch-20261125T035000Z-assess-shape`; branch `assessment/assess-shape-backfill-20261125`; worktree `.specify/queue/worktrees/assess-shape-backfill-20261125`; base SHA remoto `266437bbfa` (ref local stale).
- **Entrega**: 54 `concept.md` (30 novos, 2 reescritos, 22 ao lado de `shape.md` fino) + 15 `problem.md` de pré-requisito (`116` + 14 do `048`–`066`). Nenhum veredito/intake/research/spec/gate/CI/código alterado; `shape.md`/`define.md` antigos intactos.
- **Evidência local ([EV])**: 54/54 com Slug exato, 3 opções e seções canônicas; gate PASS (`87` pisos, `GATE_RC=0`, 03:50:13Z→04:00:27Z); `git diff --check` RC 0.
- **[NV]**: CI remoto, ACR e merge até observação ao vivo; PR #410 mesclado por `lfgranja` às 02:56:17Z, sem intervenção desta sessão. Nenhum merge de `main`, deploy ou force-push.

## Sessão: flora - revisita canônica de decision.md (append-only)

- **Identidade e baseline**: `session_id` = `orch-20261125T042500Z-assess-decide`; branch `assessment/assess-decide-revisit-20261125`; worktree `.specify/queue/worktrees/assess-decide-revisit-20261125`; base SHA remoto `f13d321c7a2b`.
- **Entrega**: 62 `decision.md` no formato canônico (6 critérios, Verdict, racional, handoff), 62 × `go` preservando o histórico; `problem.md`/`concept.md` criados para `114` e `115`. Nenhum intake/research/spec/gate/CI/código alterado.
- **Evidência local ([EV])**: 62/62 com scorecard válido e veredito histórico; gate PASS (`87` pisos, `GATE_RC=0`, 04:38:21Z→04:48:58Z); `git diff --check` RC 0.
- **[NV]**: CI remoto, ACR e merge até observação ao vivo; PR #410 mesclado por `lfgranja` às 02:56:17Z, sem intervenção desta sessão. Nenhum merge de `main`, deploy ou force-push.

## Sessão: flora - canonicalização final de decision.md (append-only)

- **Identidade e baseline**: `session_id` = `orch-20261125T050500Z-assess-decide-final`; branch `assessment/assess-decide-final-20261125`; worktree `.specify/queue/worktrees/assess-decide-final-20261125`; base SHA remoto `2b2658e9b21f`.
- **Entrega**: 42 `decision.md` canônicos, completando 111/111; 42 × `go` preservando o histórico, incluindo matriz P01–P34 do Sanderson e 188 IDs do assessment de arquitetura. Nenhum spec/gate/CI/código alterado.
- **Evidência local ([EV])**: 42/42 com scorecard de 6 critérios e seções condicionais; `ALL_CANONICAL 111/111`; `git diff --check` RC 0. Gate em verificação neste ciclo.
- **[NV]**: CI remoto, ACR e merge até observação ao vivo; PR #410 mesclado por `lfgranja`, sem intervenção desta sessão. Nenhum merge de `main`, deploy ou force-push.

### Suplemento — gate (2026-11-25T05:29Z, append-only)

- `[EV]` gate local: 1ª execução timeout em 1200 s na compilação; 2ª **PASS** (`87` pisos, `GATE_RC=0`, 05:26:55Z→05:29:02Z) com target aquecido, `TMPDIR` gravável e `CARGO_BUILD_JOBS=2`. CI remoto segue `[NV]` até o head do PR.

## Decisão 80/20 — ciclo 123 download autenticado (2026-11-25T05:50Z, append-only)

- **session_title**: `flora - corrige download autenticado de arquivos em /files`; `session_id`: `orch-20261125T054000Z-lightsout`; branch `fix/123-authorized-file-download`; worktree `.specify/queue/worktrees/lightsout-20261125`; base `github/dev@74f1eda10b17`.
- **Critério**: `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador **3125**. Candidato `BF-07` (CORREÇÃO): download em `/files` usa `<a href>` sem `Authorization` e retorna 401 no endpoint autenticado; impact 5 × confidence 5 × fechamento 4 × effort⁻¹ 4 × risk⁻¹ 4 = **1600/3125**. Alternativas: delete na UI 720, WS revalidação 432, quota transacional 384, deep-link de busca 144.
- **Consumidor**: membro autenticado que fez upload e clica em “Baixar” em `/files` — comportamento observável, não artefato do ciclo.
- **DoD**: com sessão válida, o clique em “Baixar” executa `fetch` com `Authorization: Bearer`, recebe `200` e gera download com o nome/bytes do arquivo; `401` continua acionando `authState.lockSession()`. Prova: `cd apps/frontend && bun run test:unit -- --run --project server tests/unit/filesDownload.test.ts` e `bun run test:e2e -- --grep "authorized download"`. Fecha `BF-07` (e contribui para o P0 “upload/download real” de `OBJETIVO.md`).
- **Fluxo**: R5 (bug reportado) com `.specify/bugs/authorized-file-download-401/{bug,assessment,fix,test}.md`; gate autoritativo `check_gate_integrity.py` e CI GitHub permanecem inalterados.

## Escalonamento ao SWE — promoção #433 (2026-11-25T06:50Z, append-only)

- **Contexto**: `session_title` = `flora - corrige download autenticado de arquivos em /files`; PR de ciclo [#432](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/432) mesclado em `dev` em `f2967373ead0` às 06:41:14Z; PR de promoção [#433](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/433) aberto para `dev→main`. Nenhum agente mesclou `main`, executou deploy, habilitou auto-merge ou force-pushou.
- **Inventário implementado**: `downloadBlob` com Bearer/lock em 401; `FilePreview` com botão e object URL; chave `file.downloadFailed`; 2 testes unitários; Passo 5c no smoke; bug flow e roteiro/evidência; `.gitignore` para artefatos Playwright. PRs [#425](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/425)–[#431](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/431) normalizaram 111/111 assessments. Fora de escopo: backend, migration, gate, required checks, ADR, credenciais e deploy.
- **Evidência confirmada**: `[EV]` gate local PASS (87 pisos, 05:48:17Z→06:03:01Z); check/lint/unit 2/2 PASS; required checks remotos SUCCESS no head exato `f2967373ead0`; `[EV]` `e2e-browser` remoto SUCCESS (`4 passed`) em `fc88a0930540e066cd143319b8bb155fbfeceb69`, [run](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/actions/runs/45561750102/job/139026845488). E2E local `blocked` por três falhas de provisionamento, registrado sem fingimento; automação pendente. Correção ao comando de prova do parágrafo anterior: o E2E é o smoke completo (`bun run test:e2e`), não um `--grep`.
- **ACR — idas e vindas**: autor `orch-20261125T054000Z-lightsout` → revisor independente. PR #432 `correct` (2 P3); promoção #433 R1 `changes_requested` (1 alta, 2 médias: e2e remoto antes `[NV]`, `mirror` FAIL omitido, rollback em branch errado) corrigidas no corpo; R2 `correct` 0 achados. URLs de comentários no corpo do PR #433.
- **O que resta ao SWE**: decidir promoção em `main`; investigar `mirror` FAIL por divergência do espelho Forgejo ([job](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/actions/runs/45562452695/job/139029160384)); conferir proteção de branch/ausência de auto-merge e force-push; validar download em produção se promovido; agendar script de provisionamento E2E local; observar expiração de `FLORA_BOOTSTRAP__*` até 29/11 e autorizações SE para RLS/mutação CI. Nenhum agente executou esses passos.
- **Riscos/rollback**: se promovido, reverter o merge de promoção em `main` e sincronizar `dev`; reverter apenas `f2967373` em `dev` não remove código de `main`. Efeitos de produção permanecem `[NV]`.

## Decisão 80/20 — ciclo 124 exclusão de arquivos (2026-11-25T07:10Z, append-only)

- **session_title**: `flora - exclusao de arquivos em /files`; `session_id`: `orch-20261125T070400Z-lightsout2`; branch `fix/124-file-delete-ui`; worktree `.specify/queue/worktrees/lightsout-124`; base `github/dev@cab1cab8ed74` (PR #433 de promoção está GREEN e escalado ao SWE — não mesclado por agente).
- **Critério**: `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador **3125**. Candidato escolhido: `BF-residual` — exclusão de arquivos em `/files` (IMPLEMENTAÇÃO de UI sobre backend pronto): 4 × 5 × 4 × 3 × 3 = **720/3125**. Alternativas: WS pós-handshake 432, quota agregada 384, deep-link de busca 144.
- **Consumidor**: dono de arquivo em `/files` que precisa removê-lo; comportamento ausente → a lista só oferece “Baixar” (`FilePreview.svelte:39-45`), embora `DELETE /api/v1/files/{id}` exista (`files.rs:98,308-329`), seja coberto por contrato (`contract/files.rs:483-548`) e `FileStore.removeFile` esteja órfão (`FileStore.svelte.ts:20-22`).
- **DoD**: cada arquivo em `/files` tem ação “Excluir” com confirmação acessível; o clique envia `DELETE` autenticado, só remove o item local após `204`, mostra erro pt-BR em `403`/outras falhas, e o arquivo não reaparece após `page.reload()`; `auditAccessibility` continua sem achados. Comandos de prova: `cd apps/frontend && bun run check && bun run lint && bun run test:e2e` e `python3 scripts/ci/check_gate_integrity.py`. Fecha o item residual P0 “arquivos básicos” de `OBJETIVO.md:69` / `ROADMAP.md:72`.
- **Fora de escopo**: backend, migrations, gate floors, required checks, papéis `file:delete` (contrato atual usa owner_id), login, deploy e promoção `main`.

### Resultado e evidência remota — ciclo 124 (2026-11-25T07:38Z, append-only)

- `[EV]` PR [#435](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/435) mesclado em `dev` em `bfc51d100317` às 07:37:25Z; required checks SUCCESS no head `40d299e246`; `e2e-browser` remoto SUCCESS com o Passo 5d ([run](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/actions/runs/45568843684/job/139050220020)); E2E local permanece `blocked` por provisionamento. ACR `correct` com 3 P3 corrigidos. Nenhum merge de `main`/deploy por agente.

## Decisão 80/20 — ciclo 125 revalidação WS (2026-11-25T08:05Z, append-only)

- **session_title**: `flora - revalidacao de sessao no websocket`; `session_id`: `orch-20261125T080000Z-lightsout3`; branch `fix/125-ws-session-revalidation`; base `github/dev@4f619cb28e8d` (PR #433 de promoção GREEN e escalado ao SWE, não mesclado por agente).
- **Critério**: `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador **3125**. Candidato escolhido: revalidação de sessão pós-handshake no WS: 4 × 3 × 3 × 3 × 4 = **432/3125**. Alternativas: quota agregada 384, deep-link de busca 144.
- **Consumidor**: membro autenticado cuja sessão é revogada por logout/rebaixamento com `/api/v1/ws` aberto; hoje `websocket.rs:116-150,183-201` valida apenas no upgrade e `handle_socket:482-519` captura `user_id/org_id` para toda a vida do socket, permitindo Subscribe/SendMessage/fanout após revogação.
- **DoD**: (1) token/JTI retido no socket e revalidado por `verify_bearer_token` em ações do cliente e no fanout com TTL de 30 s (não por frame); (2) sessão revogada/expirada produz `WsServerMessage::Error{code:"SESSION_INVALID"}` + close `1008` e encerra o loop; (3) erro de serviço (500) não desconecta; (4) contrato DB novo prova revogação após conexão sem novo handshake, com piso `websocket` 8→9 em lockstep; (5) gate PASS (88 pisos) e CI verde. Cliente já trata `1008`/`unauthorized` com `authState.lockSession()`, sem mudança de frontend.
- **Fora de escopo**: multi-node/Valkey, rotação de token via query sem reconectar, mudança de contrato REST, ticket de quota e deep-link de busca.

### Resultado local — ciclo 125 revalidação WS (2026-11-25T08:09Z, append-only)

- `[EV]` Código/contrato/floors implementados nos 8 paths do ciclo: `websocket.rs` revalida com TTL de 30 s e encerra com `SESSION_INVALID`/`1008` em `401` (erro de serviço preserva o socket, token nunca logado); `contract/websocket.rs:298` cobre revogação pós-conexão sem novo handshake; `check_gate_integrity.py:45` e `rust.yml:113` elevam o piso `websocket` a 9 em lockstep. `rustfmt --edition 2024 --check` RC 0; `git diff --check` RC 0.
- `[NV]` Contrato DB não rodado neste worker (requer `FLORA_DATABASE__POSTGRES_URL`), gate/CI remoto não observados aqui; o gate PASS de 88 pisos é critério de aceite a ser confirmado pelo orquestrador. Nenhum stage/commit/push/merge/deploy executado.
- **Comandos de prova ao orquestrador**: `cargo test -p flora-tests contract::websocket::db_ws_revoked_after_connect_rejected -- --ignored --test-threads=1`; `python3 scripts/ci/check_gate_integrity.py` com `TMPDIR` gravável (esperado 88 pisos); required checks `rust-build`/`db-tests` no head do PR. Detalhes em `.specify/validations/125-ws-session-revalidation/evidence.md`.

### Verificação local concluída — ciclo 125 (2026-11-25T08:20Z, append-only)

- `[EV]` `cargo test -p flora-tests db_ws_revoked_after_connect_rejected -- --ignored --test-threads=1` 1 passed com PG18 descartável (container temporário removido); `cargo fmt --all -- --check` RC 0; `cargo check -p flora-api` 0 erros; `cargo clippy -p flora-api -p flora-tests --all-targets -- -D warnings` RC 0; `check_gate_integrity.py` PASS (88 pisos, 08:16:34Z→08:17:16Z). CI remoto permanece `[NV]` até o head do PR.

## Decisão 80/20 — ciclo 126 quota agregada (2026-11-25T15:35Z, append-only)

- **session_title**: `flora - quota agregada transacional`; `session_id`: `orch-20261125T153000Z-lightsout4`; branch `fix/126-aggregate-quota`; base `github/dev@cbf39dbb22c0` (PR #433 MERGED em `main` por `lfgranja` às 14:57:14Z — não reaberto por agente).
- **Critério**: `impacto4 × confiança4 × fechamento3 × esforço⁻¹2 × risco⁻¹4 = 384/3125`; alternativa deep-link de busca = 144 e exige decisão de produto sobre destaque/query params. Consumidor: membro/admin que faz uploads sucessivos no mesmo workspace e precisa que a quota agregada seja respeitada (P0 `ROADMAP.md:72`, `OBJETIVO.md:69`).
- **DoD**: upload `413` quando `SUM(size_bytes)` ativo + novo arquivo excede limite de org/workspace, em transação com `pg_advisory_xact_lock` sem nova migration; ambos os caminhos (`upload_file` e `create_file`) usam o mesmo método; contrato DB `db_aggregate_quota_rejects_second_upload` cobre 201 → 413, 1 linha no DB e 0 blob órfão; piso `files` 7→8 em lockstep; gate PASS (89 pisos) e CI verde. Fora de escopo: restore de soft-deleted sem bytes, purge/storage cleanup e deep-link de busca.

### Verificação local concluída — ciclo 126 (2026-11-25T15:42Z, append-only)

- `[EV]` `cargo test -p flora-tests db_aggregate_quota_rejects_second_upload -- --ignored --test-threads=1` 1 passed e `contract::files::db_` 8 passed em PG18 descartável (`:15436`); `cargo fmt --all -- --check` RC 0; `cargo check -p flora-core -p flora-api -p flora-tests` 0 erros; `cargo clippy -p flora-core -p flora-api -p flora-tests --all-targets -- -D warnings` RC 0; `check_gate_integrity.py` PASS (89 pisos, 15:40:59Z→15:41:01Z). Um erro de compilação do teste por `Config` não importado foi corrigido e o re-run passou. CI remoto permanece `[NV]` até o head do PR.

## Configuração de deploy — 2026-11-23 (append-only)

- **Âncora:** checkout `fix/promo-355-conflict` @ `eabbdba`; `github/main = 2551c09f`; nenhuma troca de branch, commit, push, merge ou deploy.
- **Entrega:** contrato de quatro workflows manuais com branch guard (`dev` → staging, `main` → produção), webhooks por ambiente e fail-closed; `scripts/ci/check_deploy_workflows.py` no `rust-build` + self-test; `scripts/deploy/check_endpoints.py` com self-test; runbook `docs/governance/deploy-coolify-cloudflare.md`.
- **Evidência:** validadores e `check_gate_integrity.py` PASS; live production `ok=true`; live staging `ok=false` (web `/`, `/config.js` e `bootstrap/status` falhando).
- **[NV]:** Coolify/Cloudflare ao vivo, segredos `COOLIFY_STAGING_*` / `COOLIFY_PRODUCTION_API_DEPLOY_WEBHOOK` e DNS de staging. Pendentes humanos no runbook, incluindo remoção de `FLORA_BOOTSTRAP__*` até 2026-11-29.

## Configuração ao vivo — 2026-11-23 (append-only)

- **Credenciais:** token do Coolify em `.tokens` e token do Cloudflare com acesso à zona `mdmv.qzz.io`; `gh` com escopo `workflow`. Nenhum valor de segredo registrado.
- **Coolify:** healthchecks habilitados em três apps; `Flora Web - Staging` criada com `FLORA_API_BASE_URL`; env de staging definida; três webhooks de deploy provisionados no GitHub; DNS `flora-staging-web` criado no Cloudflare.
- **Deploys:** staging API e web disparados; primeiro build da web falhou por `/apps/frontend/apps/frontend/Dockerfile`, corrigido para `/Dockerfile` e redeploy disparado. Resultado final no runbook §8.
- **[NV]:** promoção `dev→main` da web de produção e remoção de `FLORA_BOOTSTRAP__*` em produção até 2026-11-29 — decisões humanas.

## Resultado final — 2026-11-23T16:08Z (append-only)

- **Deploys:** staging API e web `finished`; `check_endpoints.py` `ok=true` em produção e staging, com CORS por origem correto.
- **Pendente humano:** `bootstrap/status` de staging retorna `available:false` — reset do DB de staging (ação destrutiva) não executado; produção intocada.
- **Registro:** runbook `docs/governance/deploy-coolify-cloudflare.md` §8 com a matriz final de evidências.

## Resultado final das ações Tier 4 — 2026-11-23 (append-only)

- **Zero state:** API de staging repontada para `flora-staging-db` (antes usava o DB de produção `mdmv_core`); `bootstrap/status.available=true` confirmado após redeploy. Healthcheck da API reabilitado (container atual ainda sem recriação, status `running:unknown`).
- **Produção:** variáveis `FLORA_BOOTSTRAP__*` removidas; Flora Web promovida para `main` e redeployada (`running:healthy`); API `running:healthy` em `main`. `bootstrap/status` segue `available=false` (instalação consolidada).
- **Segredos:** `manual_webhook_secret_github` das duas APIs rotacionados; GitHub sem hooks (0).
- **Verificação:** `check_endpoints.py` `ok=true` em produção e staging (7 sondas 200 cada, CORS correto); validadores e `git diff --check` PASS. Nenhum merge/force-push/PR executado. Runbook §8–§9 é o registro canônico.

## Fechamento verificativo e promoção observada — 2026-11-25T18:37Z (append-only)

**`session_title`:** `flora - fechamento verificativo pós ciclo 126` · **`session_id` (máquina):** `orch-20261125T181500Z-ciclo128-closure`. Esta é a nota corrente; as anteriores são histórico superscriptado. Nenhuma linha existente foi alterada — as notas de 2026-11-23 permanecem intactas.

### Âncora e ciclo

- **ALVO:** `/home/luis/development/MDMV/projetos/flora`. Autoridade confirmada no Bloco 0.a: gate `python3 scripts/ci/check_gate_integrity.py` (constituição v1.4.0 / ADR-0003), CI GitHub Actions, CLI `gh`, merge autônomo em `dev` sob GREEN sem aprovador distinto; `dev → main` e deploy são competência humana (ADR-0003 / `AGENTS.md:104`).
- **Âncora ao vivo:** `github/dev = 75548f8deae468239212e102bb7dd36791e2f374`, `github/main = a075a6ea8be891f4c7bca359e822a5c6830f75da` (após `git fetch github dev main`). Checkout compartilhado preservado em `fix/promo-355-conflict @ eabbdba632`.
- **Desfecho:** Blocos 0.a–8 executados; **nenhum ciclo novo aberto** (porta 0.9, `backlog_de_fechamento` sem candidato elegível). Zero arquivos versionados alterados por código, zero PR/merge/deploy por agente. O incremento que fecha esta janela é o do ciclo 126, já mesclado em `dev` e agora promovido a `main`.

### Evidência confirmada

- `[EV]` 18:21Z — [#438](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/438): REST `open`/`behind`/`merged:false`, 6/6 checks pass; porém `git merge-base --is-ancestor 1783000c7f github/dev` → RC 0 e `github/dev` é o merge `75548f8dea` (autor `lfgranja`, 15:51:51Z). Trabalho entregue; estado da API obsoleto (`merge_commit_sha` `72d7bec…` = ref temporário). Nenhum re-merge tentado.
- `[EV]` 18:21Z — [#439](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/439): REST e GraphQL convergem em `merged: true`, `mergedAt = 2026-11-25T18:19:18Z`; `github/main` avançou para `a075a6ea8b`. **Decisão humana** — nenhum agente mesclou `main`, usou auto-merge/`--admin`, force-pushou ou disparou deploy.
- `[EV]` 18:37Z — gate em worktree limpa criada de `github/dev`: `gate-integrity: PASS`, 89 pisos em 11 legs, `GATE_RC=0`; `deploy-workflows: PASS` + self-test. Worktree removida (`REMOVE_RC=0`).
- `[EV]` 16:13Z — check-run `e2e-browser` no head exato `75548f8dea`: `success`, 16 linhas `WCAG 2.2 AA …: sem achados` (/tasks, /channels, /dms, dark mode, /settings), `4 passed`. `codegraph status`: RC 0, 278 arquivos / 2.994 nós / 7.344 arestas.
- `[EV]` 18:37:05Z — `git worktree list`: 4 worktrees (as 3 originais preservadas + compartilhada), 0 stashes, `git status --short` idêntico ao inventário inicial.

### Roteiro de testes e evidência

Roteiro/evidência do incremento entregue: `.specify/validations/126-aggregate-quota/test-roadmap.md` e `evidence.md`; contrato `db_aggregate_quota_rejects_second_upload` (201 → 413, 1 linha ativa, 0 blob órfão); fechamento em `.specify/queue/cycle-126-final.md`. ACR: `correct`, 0 bloqueadores (`.specify/queue/acr-126.md`, `acr-promo-439.md`; comentário público em [#439](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/439#issuecomment-7167694682)). Nenhuma ACR nova foi necessária: esta sessão não produziu código. Registro completo desta sessão: `.specify/queue/cycle-128-closure.md`; ledger `.specify/queue/concurrency.jsonl` linhas 163–164 (`jq -e` RC 0).

### Dívidas / backlog vivo (Bloco 2)

- **Implementação:** nenhuma elegível. BC-01 (axe) `[EV]` fechado em `6288a85693` (ciclo 112) e provado no CI de 126; BC-02 (autoria no chat) fechado no ciclo 116 / [#390](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/390); BC-03 (DMs) é placeholder deliberado de superfície P2, fora do Seed.
- **Autorização:** BC-04 (reset do DB de staging `available:false`), BC-05 (`FLORA_BOOTSTRAP__*` / rotação), BC-11 (12 itens reviewer-owned em `specs/085-local-first-seed/checklists/security.md`), gap 0.7 (deploy automático em `main`: os quatro workflows são `workflow_dispatch`-only por design em `scripts/ci/check_deploy_workflows.py:54,82-83`).
- **Capacidade:** BC-06 (E2E com sessão real), BC-07 (volume gravável em staging), BC-08 (fixture/reset), BC-09 (RAM para axe local), BC-10 (21 advisories, 5 high), BC-13 (carga/OOM em 2vCPU/4GB).
- **REFINIMENTO:** BC-12 (títulos do índice de research), BC-14 (reconciliação de docs com ciclos >111). `ROADMAP.md`/`OBJETIVO.md` seguem desatualizados na prosa (último ciclo narrado 047/038), enquanto `feature.json` ancora `specs/110-mutation-pilot` e 112–126 não geraram `specs/`. Gaps de rastreabilidade, não bloqueio de gate.
- **Isolamento:** checkout compartilhado com 8 tracked + 7 untracked modificados e três worktrees órfãs preservados; dono deve reconciliar. Nenhum stash promovido, nenhuma branch apagada.

### O que resta ao SWE

Promoção já decidida; executes o deploy de produção manualmente via `workflow_dispatch` em `.github/workflows/docker-frontend.yml` e `.github/workflows/docker-production-api.yml` se ainda não tiver sido disparado. Investigar/fechar a divergência REST↔git do [#438](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/438). Triardos itens BC-04 a BC-13 acima com URLs em `.specify/queue/cycle-128-closure.md`. Decidir escopo de DMs, gap 0.7 e convenção de rastreabilidade SDD para ciclos leves. Verificar ao vivo proteção de branch e ausência de auto-merge antes de qualquer promoção futura.

### `[NV]`

Efeitos de deploy em produção, estado ao vivo de proteção de branch/aprovadores e decisões humanas pendentes não foram observados por esta sessão. `[INF]`: plausibilidade de que as três worktrees órfãs pertençam a sessões alheias — preservadas por precaução, não herdadas. Nenhuma afirmação remota nesta nota foi reclassificada como fato sem comando executado e saída colada.

## Fechamento lights-out — 2026-11-26T04:49Z (append-only)

**`session_title`:** `flora - fechamento verificativo pós PR 440 e incidentes de deploy/mirror` · **`session_id`:** `orch-20261126T044941Z-ciclo129-lightsout`. Esta é a nota corrente; as anteriores são histórico. Nenhuma linha pré-existente foi alterada.

- **Âncora `[EV]`:** `github/dev=b44b53cdeae468239212e102bb7dd36791e2f374`, `github/main=a075a6ea8be891f4c7bca359e822a5c6830f75da`; checkout compartilhado preservado em `fix/promo-355-conflict@eabbdba632`. PRs abertos: zero. #438, #439 e #440 mesclados.
- **Gate `[EV]`:** check-runs no head exato `b44b53cdea`: `frontend-build`, `rust-build`, `db-tests`, `e2e-browser`, `supply-chain-vet` success; `dependency-review` skipped (PR-only, permitido). Proteção em `dev`/`main`: 4 contexts required, `strict=true`, `enforce_admins=true`, sem reviews obrigatórios. Falhas observadas (`mirror` e dois `build-and-push`) são **advisory**, fora dos required contexts.
- **Incidentes `[EV]`:** mirror falha no guard `git merge-base --is-ancestor forgejo/dev HEAD` (RC 1) porque `origin/dev=1910d1c7d5` contém 3 commits ausentes do GitHub (o único arquivo é `.forgejo/workflows/github-evidence.yml`); os dois deploy de staging falham com `curl ... 401` no webhook Coolify após o PR #440 só ter mudado triggers/`if:` — o passo `curl` e `COOLIFY_API_TOKEN` são inalterados desde o run `success` de 20/11 ([run 44838081848](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/actions/runs/44838081848)).
- **Bloco 5:** critério `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador 3125. Credenciais (480) e divergência Forgejo (240) exigem autorização/decisão Tier-4; política CD (360) já está implementada no #440 e aguarda confirmação; RLS/DMs/reviewer-owned/bootstrap/capacidade são autorização ou capacidade; backfill SDD tem `fechamento=0`. **Nenhum candidato elegível e autonomamente executável** — sem DoD de novo ciclo, sem Bloco 6.
- **Execução `[EV]`:** nenhum PR, commit, merge, deploy, force-push ou troca de branch; 0 stashes; 5 worktrees alheias/órfãs preservadas; nenhuma branch apagada. `codegraph status` RC 0 sem reindex; nenhum HTML Archify versionado para finalizar.
- **Capacidade:** três subagentes falharam com `ENOSPC` no diretório de sessões do harness (`~/.omp/agent/sessions/...`, cota local apesar de 42 GB livres em `/home`); não re-tentei dispatch e conduzi o diagnóstico inline. Gate agregado local não rodado — venue remota é a autoridade e os required checks já estão verdes no head exato.
- **Escalonamento:** `.specify/memory/INBOX-flora-tudo-que-preciso-do-swe-2026-11-26.md` com 10 itens classificados como NOVOS/REITERADOS e ligados ao `next_action` `needs_external_access` do handoff de 25/11. Fechamento na porta 0.9.4: pendências restantes são autorização/capacidade humanas, não trabalho autônomo elegível.
- **`[NV]`:** validade real das credenciais Coolify (valores não lidos), decisão de reconciliação Forgejo, confirmação da política de CD, deploy/efeitos em produção e estado remoto após 04:49Z.

## Fechamento verificativo — 2026-11-26T19:40Z (orquestração 80/20 v4.9, append-only)

**`session_title`:** `flora - fechamento verificativo do ciclo 80/20 v4.9`. Nota corrente; as anteriores ficam intactas. Nenhuma linha pré-existente foi alterada.

- **Âncora `[EV]`:** ALVO `/home/luis/development/MDMV/projetos/flora`; FONTE_FACTORY ao vivo `18be3fb3` (o prompt registrou `b1deab1`; divergência registrada, nada transplantado). `github/dev=b44b53cdea197046becdcb3e494af330e16a85c7`, `github/main=a075a6ea8be891f4c7bca359e822a5c6830f75da`, `origin/dev=1910d1c7d5` (mirror Forgejo divergente). Correção: a nota de 04:49Z registrou o full SHA de `dev` como `b44b53cdeae468...`; o valor real é `b44b53cdea1970...` (o prefixo `b44b53cdea` está correto).
- **Autoridade `[EV]`:** `gh api .../branches/dev/protection` e `.../branches/main/protection` → RC 0 com contexts required `db-tests`, `dependency-review`, `frontend-build`, `rust-build`. Gate autoritativo do ALVO: `python3 scripts/ci/check_gate_integrity.py`. `gh pr list --state open` → `[]`: fila de drenagem vazia. Gate da factory (`check_production_gate.py`, `hub_docs_gate.py`, quatro scripts SDD) ausente no ALVO — **N/A** por decisão registrada, nunca importado.
- **Gate `[EV]`:** em worktree limpa criada de `github/dev` (`.specify/queue/worktrees/orch-20261126-audit`). Primeira execução RED por causa local: cache `cargo` com `cc-1.4.4` sem `src/target/` (`E0583`/`E0599`, rc=101), não por política ou código do repo. Restaurados os quatro arquivos do tarball oficial `~/.cargo/registry/cache/.../cc-1.4.4.crate` (fora do repo); `cargo test -p flora-tests -- --ignored --list` → rc=0, **89 contratos ignored**. Reexecução: `gate-integrity: PASS` (11 legs / 89 pisos, `gate_rc=0`); `deploy-workflows: PASS` (`deploy_rc=0`). Nenhum required check foi relaxado.
- **Check-runs ao vivo no head exato `[EV]`:** `frontend-build`, `rust-build`, `db-tests`, `e2e-browser`, `supply-chain-vet`, `branch-protection-audit` = success; `dependency-review` = skipped (PR-only, permitido); `mirror` e dois `build-and-push` = failure, todos advisory, fora dos contexts required.
- **Bloco 2/3 `[EV]`:** contagens por comando — 99 assessments, 101 specs, 8 bugs, 97 validations, 97 releases, constituição v1.4.0; `analyze.md`/`converge.md` em 60 specs; 41 specs sem esse par; 13 assessments só-decisão; 5 ciclos com validação/release sem spec. `.specify/feature.json` ancora `specs/110-mutation-pilot`. Backlog `backlog_de_fechamento` enumerado em 19 itens (autorização/capacidade/refinamento); nenhum `IMPLEMENTAÇÃO`/`CORREÇÃO` com consumidor externo nomeado e comportamento observável.
- **Bloco 5 `[EV]`:** critério `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador 3125. Credenciais (480), divergência Forgejo (240) e política de CD (360) exigem decisão Tier-4; RLS/DMs/reviewer-owned/bootstrap/capacidade são autorização ou capacidade; backfill SDD tem `fechamento=0`. **Nenhum candidato elegível** — sem DoD de novo ciclo, sem Bloco 6 e sem novo PR.
- **Execução `[EV]`:** zero commit, PR, merge, deploy, tag, force-push ou troca de proteção. `AGENTS.md` contém a versão aprovada no working tree (`# Repository Guidelines`, oito seções), sem PR — promoção a branch/PR bloqueada pelo escopo do pedido aprovado (escrita em working tree) e pelo fato de o arquivo já estar sujo de sessão anterior. 5 worktrees preservadas por decisão registrada, 0 stashes, nenhum heartbeat ativo; a worktree temporária de auditoria é de diagnóstico e não contém trabalho de entrega. `/init` não foi executado por risco de sobrescrever `AGENTS.md`; `codegraph status` RC 0, índice atual (278 arquivos / 2.994 nós / 7.344 arestas); Archify sem consumidor nomeado, nada finalizado.
- **Escalonamento:** o pacote 7b.4 segue em `.specify/memory/INBOX-flora-tudo-que-preciso-do-swe-2026-11-26.md` e nas fontes citadas; nenhum agente mesclou `main`, habilitou auto-merge ou disparou deploy.
- **`[NV]`:** validade real das credenciais Coolify, reconciliação Forgejo, confirmação da política de CD, efeitos de deploy em produção e qualquer estado remoto posterior a esta observação.

### Correção append-only — 2026-11-26T19:50Z (referência de escalonamento)

- A linha 1144 cita `.specify/memory/INBOX-flora-tudo-que-preciso-do-swe-2026-11-26.md` como local do pacote. **`[EV]` o arquivo não existe neste checkout**: `ls` retornou `No such file or directory` e `find .specify/memory -maxdepth 1 -name 'INBOX*'` listou apenas `INBOX-correcoes-revisao-interagentes-2026-11-21.md`. O pacote de escalonamento é o texto desta nota (`STATE.md:1133-1145`), não aquele caminho. A referência anterior fica marcada como histórica/`[NV]` e não deve ser usada como link de ação.

## Fechamento verificativo — 2026-11-29T12:14Z (drenagem de PRs e escalonamento, append-only)

**session_title:** `flora - drenagem de PRs e fechamento 80/20 v4.9` · **session_id:** `orch-20261129-121000Z-ciclo80v49`.

- **[EV]** FONTE_FACTORY ao vivo `18be3fb3` (o prompt registrou `b1deab1`); nada transplantado. Gate autoritativo do ALVO `python3 scripts/ci/check_gate_integrity.py` (11 legs / 89 pisos); CI GitHub Actions; CLI `gh`; superfície CLI/HTTP, com Chromium/WCAG advisory. Venue 0.8: remoto, por baseline conhecido de timeout do gate agregado local; nenhum gate agregado local executado nesta janela.
- **[EV]** Âncora: `github/dev=e47eadefac`, `github/main=a075a6ea8b`; checkout local em `fix/consolidate-checkout-20261127@87fa2dab8e`, 1 worktree, 0 stashes; `git diff github/dev -- AGENTS.md` vazio — o `M AGENTS.md` do status é defasagem do HEAD local, não reintrodução de afirmações obsoletas.
- **[EV]** Fila drenada: PR [#443](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/443) (`dev→main`, head `e47eadefac`) aberto, 4 required contexts verdes e `mirror` advisory FAIL; revalidação publicada em https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/443#issuecomment-7255668110 . PR [#444](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/444) (base `dev`, head `0969c26684`) GREEN, ACR `correct` em https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/444#issuecomment-7255655806 . PR [#445](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/445) (base `fix/reconcile-forgejo-dev-into-github-dev`, head `1bf9995841`) GREEN, ACR sem bloqueio de código em https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/445#issuecomment-7255657410 . #444/#445 permanecem **`evidence_status: blocked`**: sem roteiro versionado em `.specify/validations/` e reconciliação Forgejo é decisão Tier-4 (FORGE-01).
- **[EV]** ACRs independentes por agentes `reviewer` em contexto limpo, vereditos advisory; nenhum `APPROVE` de LLM, nenhum merge em `dev`/`main`, deploy, force-push, auto-merge ou alteração de proteção por agente.
- **[INF]** Bloco 5: nenhum candidato `IMPLEMENTAÇÃO`/`CORREÇÃO` com consumidor externo nomeado e comportamento observável; os remanescentes são autorização/capacidade/refinamento. Sem DoD, sem Bloco 6 e sem novo PR de código.
- **[NV]** validade das credenciais Coolify, decisão de reconciliação Forgejo, efeitos de produção e qualquer estado remoto após 12:14Z.

## Fechamento verificativo — 2026-11-29T16:40Z (promoção humana observada, append-only)

**session_title:** `flora - observação de promoção humana e fechamento 80/20 v4.9` · **session_id:** `orch-20261129-164000Z-ciclo80v49-observacao`.

- **[EV]** `git fetch github dev main` atualizou `dev=e47eadefac..dbf4d34b9b` e `main=a075a6ea8b..e03820cefd`. `gh pr view` confirma [#444](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/444) MERGED às 13:55:15Z (base `dev`, merge `dbf4d34b9b`), [#445](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/445) MERGED às 13:55:17Z (merge `4c2bd5ef1d`) e [#443](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/443) MERGED às 14:13:55Z (base `main`, merge `e03820cefd`). Decisão humana observada via API; nenhum agente mesclou.
- **[EV]** `gh pr list --state open` → `0`. Check-runs nos heads atuais: `frontend-build`, `rust-build`, `db-tests` success; `dependency-review` success/skipped (PR-only). Proteção de `dev`/`main`: 4 contexts required, `strict=true`, `enforce_admins=true`, `allow_deletions=false`, sem reviews obrigatórios. FONTE_FACTORY avançou para `89059bda`; nada transplantado.
- **[EV]** Deploy automático em `main` confirmado por `gh api .../actions/runs`: `Build & Deploy Flora API — Production` success às 14:13:58Z e `Build & Deploy Flora Web — Production` success às 14:13:57Z no head `e03820cefd`; `workflow_dispatch` segue apenas como backup. Efeito real em produção: **[NV]**.
- **[EV]** ACRs prévias permanecem advisory: #444 `correct` (comentário 7255655806), #445 sem bloqueio de código (comentário 7255657410), #443 `needs_change` corrigida e revalidada. Nenhum `APPROVE` de LLM substituiu gate.
- **[INF]** Bloco 5: ainda sem candidato `IMPLEMENTAÇÃO`/`CORREÇÃO` com consumidor externo e comportamento observável; remanescentes são autorização/capacidade/refinamento. Anti-loop 0.9 respeitado: o delta registrado é real (três merges e deploy), não apenas recontagem; sem Bloco 6/7 de código por agente.
- **[NV]** validade das credenciais Coolify, efeitos de produção, estado remoto após 16:40Z e confirmação humana final da política de CD — implementada, promovida e executada com sucesso nos workflows.

## Fechamento verificativo — 2026-11-29T19:30Z (revalidação de gate e PARE, append-only)

**session_title:** `flora - revalidação de gate e PARE 80/20 v4.9` · **session_id:** `orch-20261129-193051Z-ciclo80v49-gate-recheck`.

- **[EV]** FONTE_FACTORY ao vivo `89059bda` (o prompt registra `b1deab1`, defasado); nada transplantado. Gate autoritativo do ALVO `python3 scripts/ci/check_gate_integrity.py`; CI GitHub Actions; CLI `gh`; superfície CLI/HTTP com Chromium/WCAG advisory. Venue 0.8: gate local com teto de tempo (295,54 s), remoto como autoridade de merge.
- **[EV]** Âncora ao vivo: `github/dev=dbf4d34b9b`, `github/main=e03820cefd`; checkout em `fix/consolidate-checkout-20261127@87fa2dab8e`, 1 worktree, 0 stashes, `gh pr list --state open` → `[]`; proteção de `dev` com contexts `frontend-build`, `rust-build`, `db-tests`, `dependency-review`, `strict=true`, `enforce_admins=true`. Trabalho pré-existente em `STATE.md`/`docs/PROGRESSO.md` preservado; nenhum stage, commit, merge, deploy ou force-push.
- **[EV]** Gate revalidado no estado atual, após os merges e o deploy de 29/11: `gate-integrity: PASS` (11 legs / 89 pisos, `GATE_RC=0`) e `deploy-workflows: PASS` (4 workflows automáticos por push, branch-guarded e fail-closed, `DEPLOY_RC=0`). Check-runs remotos nos heads atuais: required `success` em `dev` e `main` (`dependency-review` skipped em `main`, permitido); `mirror`, `e2e-browser`, `supply-chain-vet` e `build-and-push` também `success` — o `mirror` advisory FAIL de 26/11 não se repetiu.
- **[EV]** Correção documental: `AGENTS.md` fora reescrito mais cedo nesta janela com afirmações falsas (10 módulos/10 legs/77 pisos, deploy manual-only, `oidc_mock.rs` inexistente, axe apenas informativo). Verificação direta na fonte (`flora-tests/src/contract/*.rs` = 11 módulos, `check_gate_integrity.py:42-54` = 89 pisos, `docker-production-api.yml:7-11` = push em `main`, `flora-tests/src/oidc_mock.rs` presente, `seed-flow.e2e.ts:59` = `expect(findings).toEqual([])`) restaurou o arquivo byte-a-byte ao de `github/dev` (`git diff github/dev -- AGENTS.md` vazio). A versão no HEAD local é que está defasada em 5 linhas.
- **[EV]** Blocos 2–3: `backlog_de_fechamento` enumerado (BF-05/06, N1–N7) sem candidato com consumidor externo novo; matriz SDD fresca — 112 specs, 111 assessments, 9 bugs, 108 `validate.md`/`release.md`, gaps 001–009/025–042/043–046/085–122/123–126 e `feature.json` em 110. `check_gate_integrity.py` não lê nenhum desses artefatos: gaps são rastreabilidade, não bloqueio de gate. `codegraph status` RC 0 (305 arquivos / 3.596 nós / 9.275 arestas); Archify sem consumidor nomeado, nada finalizado.
- **[INF]** Bloco 5: PARE mantido. Critério `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador 3125; filtro eliminatório reprova 100% dos itens (autorização Tier-4/SE, capacidade de runner, consumidor interno ou `fechamento=0`). O delta de 29/11 é humano e externo, não entrega de agente, e 128/129 já produziram apenas notas (0.9.3). Nenhuma DoD nova escrita; a que fechou a janela permanece a do ciclo 126 (`create_with_quota`, #438/#439).
- **[NV]** efeitos reais em produção, validade das credenciais Coolify, confirmação humana final da política de CD e qualquer estado remoto após 19:30Z.

## Escolha 80/20 e DoD — 2026-11-30T01:21Z (RLS Fase 0, append-only)

**session_title:** `flora - RLS Fase 0: wrapper de transação tenant (incremento tasks)` · **session_id:** `orch-20261130T012127Z-rls-fase0`.

- **[EV]** Delta externo que destrava o ciclo: o SWE autorizou os cinco atos operacionais da Fase 4 do RLS, condicionados a Fases 0–3 verdes (`concurrency.jsonl` não registrava essa autorização até 29/11 16:40Z). Fila de PRs vazia; `github/dev=origin/dev=dbf4d34b9b`; gate verde nos quatro required contexts; proteção `strict=true`/`enforce_admins=true`. FONTE_FACTORY `89059bda` — nada transplantado.
- **[INF]** Bloco 5: critério `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador 3125. Único candidato que passa no filtro eliminatório: `IMPLEMENTAÇÃO` — wrapper de transação tenant com GUC derivado de `require_org()`; consumidor = membros de workspace multi-tenant (defesa em profundidade, ADR-0005); comportamento observável = `set_config('app.current_organization_id',$org,true)` como primeira instrução da transação e falha fechada sem GUC. Pontuação estimada `5×4×3×1×2 = 120/3125` (esforço alto: 9 arquivos de rotas, 91 usos de `db_pool`). Demais candidatos reprovados: advisory do checklist (`fechamento=0`), capacidade (ato do SWE, não código), prosa de docs (REFINIMENTO).
- **DoD (0.9):** artefato final = wrapper `TenantTx` em `flora-core` + migração do slice `/api/v1/tasks` + contratos DB de fail-closed e cross-org + `validate.md`/`release.md` do incremento. Consumidor nomeado = membro autenticado que cria/lista tarefas no workspace. Comando que prova = `cargo test -p flora-tests contract::tasks::db_` com GUC ativo/ausente e `python3 scripts/ci/check_gate_integrity.py` (89 pisos, `RC=0`). Item do backlog que passa a fechado = BF-05/RLS-01 sai de "autorização pendente" para "Fases 0–3 provadas em DB descartável", **sem** promoção de policies/`FORCE` em runtime — os atos operacionais da Fase 4 continuam com o SWE. As demais rotas (`channels`, `files`, `notifications`, `rbac`, `workspace`, `hitl`, `messages`, `search`) ficam explicitamente para PRs incrementais seguintes; não são reclassificadas como concluídas.

## Escalonamento 80/20 — 2026-11-30T02:29Z (RLS Fase 0, append-only)

**session_title:** `flora - RLS Fase 0: wrapper de transação tenant (incremento tasks)` · **session_id:** `orch-20261130T012127Z-rls-fase0`.

### Contexto

Ciclo aberto após o SWE autorizar os cinco atos operacionais da Fase 4 do RLS, condicionados a Fases 0–3 verdes. DoD escrita antes do Bloco 6 em `STATE.md:1535-1541`. Âncora: `github/dev@dbf4d34b9b` → `905adbe5d0` (PR #446) → `cfb3f76c2a` (reconciliação #449). `FONTE_FACTORY=89059bda`; nada transplantado.

### Inventário implementado

`flora-core/src/rls.rs` com `begin_tenant`/`TenantTx` (GUC `app.current_organization_id` via `set_config(...,true)` como primeira instrução, `reassert` antes do commit); cinco handlers de `/api/v1/tasks` migrados para a mesma transação; variantes `*_in_tx` em repositório/serviço; três contratos DB `db_` novos; piso `tasks` 4→7 em lockstep em `check_gate_integrity.py:49` e `rust.yml:117`. Fora do PR: policies/`FORCE` em runtime, papéis/credenciais, connection string, tag e as demais rotas.

### Evidência confirmada

`[EV]` `cargo fmt --all -- --check` RC 0; `cargo clippy --workspace --all-targets -- -D warnings` RC 0; `cargo test -p flora-tests 'contract::tasks::db::db_' -- --ignored --test-threads=1` → 7 passed; `check_gate_integrity.py` PASS, 11 legs / 92 pisos, RC 0. Prova em PG18 descartável: GUC válido → 1, sem GUC → 0, cross-org → 0, mutation → 1, restaurado → 0, rollback → baseline 2. Correções de desenho documentadas em `.specify/validations/127-rls-tenant-tx/db-proof-plan.md` §9. Roteiro e evidência: `.specify/validations/127-rls-tenant-tx/{test-roadmap,evidence}.md`. Check-runs required no head exato `cfb3f76c2a`: quatro verdes (dependency-review success/skipped conforme o evento).

### Agentic Code Review — idas e vindas

PR [#446](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/446): `needs_change` advisory, sem blockers P0/P1 ([comentário](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/446#issuecomment-7266714854)); P2 (guards fora da transação) e dois P3 registrados. PR [#449](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/449): `correct` ([comentário](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/449#issuecomment-7266968218)). PR [#450](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/450): `correct` ([comentário](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/450#issuecomment-7267052081)). Nenhum `APPROVE` de LLM substituiu gate. PR #447 foi fechado sem merge por topologia (`main` não ancestral de `dev`); PR #448 fechado porque o head `main` ficava BEHIND sob proteção `strict`.

### Evidência operacional

PR de entrega [#446](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/446) MERGED em `dev` às 02:07:39Z (`905adbe5d0`); reconciliação [#449](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/449) MERGED em `dev` às 02:24:11Z (`cfb3f76c2a`); `git merge-base --is-ancestor github/main github/dev` → RC 0. Promoção [#450](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/450) aberta e escalada — **nenhum merge de `main`, deploy, tag, force-push ou mudança de proteção por agente**.

### O que resta ao SWE

1. Decidir a promoção em [#450](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/450); estado remoto após 02:29Z é `[NV]`.
2. Executar os cinco atos da Fase 4 na ordem obrigatória (papéis PG, connection string, policies/FORCE staging→produção, suítes required, tag) conforme [ADR-0006](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/blob/main/docs/adr/0006-rollout-rls-sem-required-check-condicional.md) e [canário 067](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/blob/main/docs/research/2026-11-18-067-c6-canary-rls-design.md).
3. Fechar P2/P3 da ACR [#446](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/446#issuecomment-7266714854) no próximo incremento; migrar as demais rotas tenant-scoped.
4. Revalidar ao vivo os contexts do PR #450 antes de qualquer decisão.

### Riscos, limitações e rollback

RLS permanece inerte em runtime; nada foi aplicado em ambiente real. Rollback do código: revert dos merges `905adbe5d0`/`cfb3f76c2a` com sincronização em `dev`. Rollback do canário: `NO FORCE` + `DISABLE` + `DROP POLICY`, filtros da app mantidos, sem dado destrutivo.

### `[NV]`

Efeitos de promoção/deploy, estado de RLS em produção, credenciais e qualquer estado remoto posterior a 02:29Z.

### Issues relacionadas

Refs ADR-0005, ADR-0006, canário 067, PRs [#446](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/446), [#449](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/449), [#450](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/450). Nenhuma issue do GitHub fechada.

### Fechamento

Porta 0.6 atingida: incremento implementado, mesclado em `dev` e escalado ao SWE. Próximo 80/20 depende de decisão/capacidade externa; abrir ciclo novo por hábito seria loop improdutivo (0.9.3).

## Escolha 80/20 e DoD — 2026-11-30T02:34Z (RLS Fase 0b: guards na transação, append-only)

**session_title:** `flora - RLS Fase 0b: guards BOLA na transação tenant` · **session_id:** `orch-20261130T023420Z-rls-guards`.

- **[EV]** Gate de abertura v4.11: checkout compartilhado `fix/consolidate-checkout-20261127@87fa2da` com 3 tracked + 2 untracked do usuário (preservar); 1 worktree, 0 stashes; `github/dev=origin/dev=cfb3f76c2a`, `github/main=e03820cefd`, `main` ancestral de `dev` (RC 0); proteção `dev` com 4 contexts, `strict=true`, `enforce_admins=true`; `FONTE_FACTORY=89059bda`. Único PR aberto: [#450](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/450) (`dev→main`, head `cfb3f76c2a`, required contexts verdes, `UNSTABLE` por checks advisory) — **não mesclar**: registrado na fila do SWE com babysitter `active`.
- **[INF]** Bloco 5: critério `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador 3125. Candidato elegível: `IMPLEMENTAÇÃO` — variantes `*_in_tx` dos guards `ensure_workspace_in_org`/`ensure_user_in_org`, com o mesmo executor da transação tenant. Consumidor = membro autenticado que cria/atualiza tarefa informando `workspace_id`/`assignee_id`; comportamento observável = guards passam a consultar `memberships`/`workspaces` dentro do GUC da transação, eliminando o P2 da ACR [#446](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/446#issuecomment-7266714854). Pontuação `5×4×3×3×4 = 720/3125`. Candidatos reprovados: capacidade (ato do SWE), docs obsoletas (REFINIMENTO, entram como subproduto), promoção (já escalada).
- **DoD (0.9):** artefato final = `ensure_workspace_in_org_in_tx` e `ensure_user_in_org_in_tx` em `flora-api/src/tenant.rs` recebendo `&mut PgConnection`, chamados por `tasks.rs` com `tenant.executor()`; contrato DB provando workspace/assignee cross-org rejeitados sob GUC ativo; correções documentais P3 do ciclo 127 como subproduto; `validate.md`/`release.md` do incremento. Comando que prova = `cargo test -p flora-tests 'contract::tasks::db::db_' -- --ignored --test-threads=1` e `python3 scripts/ci/check_gate_integrity.py` (11 legs / 92 pisos, RC 0). Item do backlog = RLS-01 avança e o P2 da ACR #446 é fechado. Nenhuma policy/`FORCE` em runtime.



## Fechamento 80/20 — 2026-11-30T03:28Z (RLS Fase 0b, append-only)

**session_title:** `flora - RLS Fase 0b: guards BOLA na transação tenant` · **session_id:** `orch-20261130T023420Z-rls-guards`.

### Contexto

Ciclo aberto para fechar o P2 da ACR do PR 446 (guards fora da transação) antes da promoção de `dev`. DoD escrita antes do Bloco 6 em `STATE.md:1590-1596`. Âncora `github/dev@cfb3f76c2a` → merge `6ee5e824f1`. `FONTE_FACTORY=89059bda`; nada transplantado. PR 450 permanece como único artefato pendente, agora com os dois incrementos.

### Inventário implementado

`PgWorkspaceRepository::find_by_id_in_tx` e `PgMembershipRepository::find_by_user_and_organization_in_tx` (mesmo SQL das versões da trait); `ensure_workspace_in_org_in_tx`/`ensure_user_in_org_in_tx` em `flora-api/src/tenant.rs` com `Validation { field }` idêntico; quatro call sites em `flora-api/src/routes/tasks.rs` passando `tenant.executor()`; dois contratos DB existentes estendidos com IDs concretos de duas orgs (sem novos `db_`, piso `tasks=7`); helpers alinhados a `NULLIF(current_setting(...),'')::uuid`; P3 documentais do ciclo 127 corrigidos como subproduto; `validate.md`/`release.md` do ciclo 128. Nenhuma policy, role, credencial, migration, workflow ou proteção alterada.

### Evidência confirmada

`[EV]` `cargo fmt --all -- --check` RC 0; `cargo clippy --workspace --all-targets -- -D warnings` RC 0; `cargo test -p flora-tests 'contract::tasks::db::db_' -- --ignored --test-threads=1` → 7 passed, 0 failed; `check_gate_integrity.py` PASS, 11 legs / 92 pisos; `git diff --check` RC 0. PG18 descartável na porta 15438: `set_config(...,true)` + `ROLLBACK` deixa placeholder `''` — corrigido nos helpers sem enfraquecer fail-closed. Check-runs required no head `6ee5e824f1`: quatro verdes.

### Agentic Code Review — idas e vindas

PR [#451](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/451): `correct`, sem blockers ([comentário](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/451#issuecomment-7267812388)); P3 remanescente (spec 128 template). PR [#450](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/450) reavaliado no head `6ee5e824f1`: `correct`, sem blockers ([comentário](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/450#issuecomment-7267899860)); quatro P3 advisory (spec 128, §4/§7 do plano de prova, contratos com SQL local, helpers ociosos). Nenhum `APPROVE` de LLM substituiu gate.

### Evidência operacional

PR [#451](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/451) MERGED em `dev` às 2026-11-30T03:23:07Z (`6ee5e824f1`); 11 commits com paths explícitos; worktree limpa antes do merge. `git merge-base --is-ancestor github/main github/dev` → RC 0. PR de promoção [#450](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/450) aberto, comentado com este incremento, escalado ao SWE; babysitter `active`. Nenhum merge de `main`, deploy, tag, force-push ou mudança de proteção por agente.

### O que resta ao SWE

1. Decidir a promoção em [#450](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/450); estado remoto após 03:28Z é `[NV]`.
2. Fase 4 do RLS: papéis PG, connection string, policies/FORCE staging→produção, suítes required e tag, nesta ordem ([ADR-0006](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/blob/main/docs/adr/0006-rollout-rls-sem-required-check-condicional.md), [canário 067](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/blob/main/docs/research/2026-11-18-067-c6-canary-rls-design.md)).
3. P3 da ACR: preencher spec 128, alinhar §4/§7 do plano de prova ao §9, fortalecer contratos via `TenantTx`/`*_in_tx`, consolidar helpers ociosos.

### Riscos, limitações e rollback

RLS segue inerte em runtime. Rollback do código = commit reverso dos 11 commits; nenhum DDL de política precisa ser desfeito. Rollback do canário futuro: `NO FORCE` + `DISABLE` + `DROP POLICY`, filtros da app mantidos.

### `[NV]` / Issues

Promoção, deploy, credenciais e efeitos em produção. Refs ADR-0005, ADR-0006, PRs [#446](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/446), [#451](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/451), [#450](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/450). Nenhuma issue do GitHub fechada.

### Fechamento

Porta 0.6 atingida com o PR `dev→main` como único pendente deliberado, registrado com babysitter `active` e escalado ao SWE. Novo ciclo por hábito seria loop improdutivo (0.9.3).


## Escolha 80/20 e DoD — 2026-11-30T12:17Z (RLS Fase 0c: notificações na transação, append-only)

**session_title:** `flora - RLS Fase 0c: notificações na transação tenant` · **session_id:** `orch-20261130T121728Z-rls-notifications`.

- **[EV]** Gate de abertura v4.11: checkout compartilhado `fix/consolidate-checkout-20261127@87fa2da` com 3 tracked + 2 untracked do usuário (preservar); 1 worktree, 0 stashes; `github/dev=origin/dev=6ee5e824f1`, `github/main=45c2ce0de8` (promoção do PR 450 feita pelo SWE, zero PRs abertos); **`main` não é ancestral de `dev`** — reconciliação `main→dev` obrigatória antes da próxima promoção. Proteção `dev`: 4 contexts, `strict=true`, `enforce_admins=true`; gate local PASS 11 legs/89 pisos no checkout antigo; `FONTE_FACTORY=89059bda`.
- **[INF]** Bloco 5: critério `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador 3125. Candidato elegível: `IMPLEMENTAÇÃO` — migrar os 4 handlers de `flora-api/src/routes/notifications.rs` para `TenantTx`, com `*_in_tx` em `PgNotificationRepository` e guard via `ensure_user_in_org_in_tx`. Consumidor = membro autenticado que lista/marca notificações da própria organização; comportamento observável = todas as consultas de notificação passam a executar sob o GUC da transação. Pontuação `4×5×3×4×4 = 960/3125`. Reprovados: P3 documentais (REFINIMENTO, `fechamento=0`), Fase 4 (autorização Tier 4), capacidade (ato do SWE).
- **DoD (0.9):** artefato final = `*_in_tx` para os cinco métodos usados pela rota (`find_unread_by_user_and_organization`, `find_by_user_and_organization`, `find_by_id`, `mark_as_read`, `mark_all_as_read_in_organization`), `notifications.rs` sem `db_pool` fora de `begin_tenant`, contrato DB existente estendido com cenário GUC ativo/cross-org (sem novas funções `db_`), `validate.md`/`release.md` do ciclo 129. Comando que prova = `cargo test -p flora-tests 'contract::notifications::db_' -- --ignored --test-threads=1` e `python3 scripts/ci/check_gate_integrity.py` (11 legs / 92 pisos, RC 0). Item do backlog = RLS-01 avança; nenhuma policy/`FORCE` em runtime.


## Fechamento verificativo — 2026-11-30 (ciclo 130: herança e consolidação, append-only)

- **[EV]** PR [#452](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/452) (`feature/129-rls-notifications`) mesclado em `dev` (`2d5c33b5fd`) com 4 required checks + advisory verdes; worktree `.specify/queue/worktrees/rls-notifications-20261130` desmontada.
- **[EV]** Branch `chore/130-inherit-and-consolidate` aberta sobre `github/dev@2d5c33b5fd`: reconciliou `github/main@45c2ce0de8` (`git merge --no-edit`), aplicou `chore/speckit-1.4.3-upgrade` (`aa7be315b8`), unificou `TenantTx` única em `flora-api/src/routes/notifications.rs` (ACR A2 do PR `#452`), preencheu `specs/128-rls-tenant-guards/spec.md` (ACR P3 do PR `#451`), atualizou `AGENTS.md` para 11 legs / 92 contratos (`tasks 7`), preservou as adições append-only locais de `STATE.md` e `PROGRESSO.md`, moveu `FLORA_AGENTS_MD_SYNTHESIS_PLAN.md` para `.specify/queue/consolidation-archive-20261127/` e removeu `libws_lint_probe3.rmeta`.
- **[EV]** Evidência executada: `contract::notifications::db_` (`6/6`), `contract::tasks::db::db_` (`7/7`) em PostgreSQL 18 descartável (`127.0.0.1:15441`, removido ao fim), `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo deny check bans licenses sources`, `cargo test --workspace` (`55 + 36 + 21 + 36 = 148 passed`), `python3 scripts/ci/check_gate_integrity.py --remote` (`PASS`, 11 legs / 92 pisos), `python3 scripts/ci/check_deploy_workflows.py` + `--self-test` (`PASS`), `bun run check && bun run lint && bun run test:unit -- --run --project server && bun run build` (`PASS`).
- **[NV]** CI remoto do PR 130, merge `--merge` em `dev`, poda de branches locais/remotas pós-merge, promoção `dev → main` e publicação de tag `vX.Y.Z`.

## Escolha 80/20 e DoD — 2026-12-01T02:25Z (RLS Fase 0d: canais e mensagens, append-only)

**session_title:** `flora - RLS Fase 0d: canais e mensagens na transação tenant` · **session_id:** `orch-20261130T0222Z-rls-channels`.

- **[EV]** Gate de abertura: zero PRs abertos; 1 worktree (checkout principal), 0 stashes, 0 branches locais pendentes; `dev=origin/dev=6f8f6ddc66`, `main=github/main=3a0c5312f6` (PR #454 MERGED às 00:36:08Z por decisão humana); `main` não era ancestral de `dev` — reconciliado na própria branch do ciclo (`feature/131-rls-channels` fast-forward para `3a0c5312f6`); proteção `dev`: 4 contexts, `strict=true`, `enforce_admins=true`; gate PASS 11 legs / 92 pisos; FONTE_FACTORY `6b11082f`. Herança: unidade 129 estava `active` órfã (heartbeat 12:20Z) mas já mergeada via PR #452 e consolidada em #453/#454 — registrada como `inherited_from` no ledger; nada material a herdar.
- **[INF]** Bloco 5: `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹` = `5×4×3×3×4 = 720/3125`. Candidato: `IMPLEMENTAÇÃO` — migrar o slice `channels`/`messages` (6 handlers, 18 usos de `db_pool`) para `TenantTx`, com `*_in_tx` em `PgChannelRepository`/`PgMessageRepository`/`PgNotificationRepository`. Consumidor nomeado = membro autenticado que lista/cria canais e publica/edita/apaga mensagens. Avança RLS-01 (Fase 0d). Reprovados: Fase 4 (autorização Tier-4), P3 documentais (REFINAMENTO, fechamento=0), demais rotas (próximos incrementos).
- **DoD (0.9):** artefato final = os 6 handlers de `flora-api/src/routes/channels.rs` executando membros/workspaces/canais/mensagens/notificações dentro de uma `TenantTx` derivada de `require_org()` (uma por handler; `reassert()` antes do commit; notificação de resposta best-effort em tx própria após o commit da mensagem); métodos `*_in_tx` nos três repositórios; contrato `contract::messaging` estendido com prova do GUC, sem novas funções `db_` (piso `messaging=5`); `validate.md`/`release.md` do ciclo 131. Comando que prova = `cargo test -p flora-tests 'contract::messaging::db_' -- --ignored --test-threads=1` (5 passed) e `python3 scripts/ci/check_gate_integrity.py` (11 legs / 92 pisos, RC 0). Item do backlog = RLS-01 avança; nenhuma policy/`FORCE` em runtime, nenhum DTO/rota/status alterado.

## Execução e fechamento local — 2026-12-01T02:44:54Z (ciclo 131: canais e mensagens, append-only)

**session_title:** `flora - RLS Fase 0d: canais e mensagens na transação tenant` · **session_id:** `orch-20261130T0222Z-rls-channels`.

### Contexto

Ciclo aberto sobre `github/dev@6f8f6ddc66` e reconciliado com `github/main@3a0c5312f6` (fast-forward; main não era ancestral de dev). Entrega: Fase 0d do RLS — o slice de canais/mensagens passa a executar sob a transação tenant, pré-condição para a promoção de policies (ADR-0005/0006). Commit de código `584ea9251d`; branch `feature/131-rls-channels`; worktree `.specify/queue/worktrees/rls-channels-20261130`.

### Inventário implementado

- Seis handlers de `flora-api/src/routes/channels.rs` usam `begin_tenant()` com `org_id` de `require_org()`, `reassert()` antes do commit e `finish_tenant_tx` com rollback preservando o erro; associação/workspace/canal/mensagem/notificação rodam no mesmo executor.
- `PgChannelRepository` (3), `PgMessageRepository` (6) e `PgNotificationRepository` (1) ganharam métodos inerentes `*_in_tx` com SQL/bindings/erros idênticos; traits intocadas.
- Notificação de resposta `best-effort` em transação tenant própria após o commit da mensagem; enriquecimento de autores (`users`) fora do escopo RLS.
- Contrato `db_cross_org_channel_access_forbidden` estendido com GUC, `reassert` e ausência de vazamento pós-commit; piso `messaging=5` e 11 legs/92 pisos inalterados.
- `specs/131-rls-channels/spec.md`, `test-roadmap.md`, `evidence.md`, `validate.md` e `release.md` do ciclo.

### Evidência confirmada `[EV]`

`cargo fmt --all -- --check` RC 0; `cargo clippy --workspace --all-targets -- -D warnings` RC 0; `cargo test --workspace` 93 passed/92 ignored RC 0; `contract::messaging::db_` 5 passed em PG18.7 descartável (`127.0.0.1:15433/flora_131`); prova RLS: GUC ativo 1/1, sem GUC 0/0, cross-org 0/0, mutação permissiva 1 (não vacuidade), restaurada 0, GUC vazio pós-commit; `check_gate_integrity.py` PASS 11 legs/92; `cargo deny` RC 0; `git diff --check` RC 0; frontend inalterado (check/lint/91 testes/build) RC 0. Baseline do DB descartável restaurado (0 policies, role removida, RLS off).

### Riscos, limitações e rollback

RLS segue inerte em runtime; nenhuma policy/FORCE/credencial/migration alterada. Rollback = `git revert 584ea9251d` (NO FORCE); filtros da aplicação permanecem como fronteira primária.

### `[NV]` e o que resta

CI remoto no head do PR, ACR independente, merge em `dev`, promoção `dev→main` e deploy: `[NV]` até observação ao vivo. Nenhum merge de `main`, deploy, tag ou force-push por agente.

## Escolha 80/20 e DoD — 2026-12-01T03:30:14Z (RLS Fase 0e: workspaces, append-only)

**session_title:** `flora - RLS Fase 0e: workspaces na transação tenant` · **session_id:** `orch-20261201T0330Z-rls-workspaces`.

- **[EV]** Gate de abertura: checkout compartilhado limpo; 1 worktree, 0 stashes, 0 branches pendentes; `dev=origin/dev=1cbcf065f8`, `main=3a0c5312f6` e `main` ancestral de `dev`; zero PRs para `dev`; PR #456 (`dev→main`, ciclo 131) OPEN/CLEAN, único pendente deliberado já escalado. Gate PASS 11 legs/92 em 1cbcf065f8. FONTE_FACTORY `525ae27a`; nada transplantado.
- **[EV]** Bloco 3/4: contagens SDD por `ls` — 116 specs, 111 assessments, 126 validations, 112 releases, 9 bugs, 140 research; scripts SDD baratos ausentes no ALVO (N/A); codegraph `Index is up to date`; `docs/architecture/` inexistente, portanto nenhum HTML Archify versionado a re-finalizar.
- **[INF]** Bloco 5: `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹` = `5×4×3×3×4 = 720/3125`. Candidato: `IMPLEMENTAÇÃO` — migrar o slice `workspace` (6 handlers, 9 usos de `db_pool`) para `TenantTx`, com `*_in_tx` em `PgWorkspaceRepository` e `PgRoleRepository`. Consumidor nomeado = membro autenticado que lista/abre/troca workspace e admin que cria/edita/apaga. Avança RLS-01 (Fase 0e). Reprovados: bugs reportados (todos já corrigidos/mergeados; nenhum com reprodução aberta), Fase 4 (autorização Tier-4), demais rotas (próximos incrementos), P3 documentais (REFINAMENTO, fechamento=0).
- **DoD (0.9):** artefato final = os 6 handlers de `flora-api/src/routes/workspace.rs` executando associação, papel, workspace (list/get/create/update/delete) dentro de uma `TenantTx` derivada de `require_org()` (uma por handler; `reassert()` antes do commit; rollback preservando o erro); métodos `find_by_organization_id_in_tx`, `create_in_tx`, `update_in_tx`, `delete_in_tx` em `PgWorkspaceRepository` e `find_by_id_and_organization_in_tx` em `PgRoleRepository`; validação de entrada preservada (validator); contrato `contract::workspace` estendido com GUC e cross-org, sem novas funções `db_` (piso `workspace=3`); `validate.md`/`release.md` do ciclo 132. Comando que prova = `cargo test -p flora-tests 'contract::workspace::db::db_' -- --ignored --test-threads=1` (3 passed) e `python3 scripts/ci/check_gate_integrity.py` (11 legs / 92 pisos, RC 0). Item do backlog = RLS-01 avança; nenhuma policy/`FORCE` em runtime, nenhum DTO/rota/status alterado.

## Execução e fechamento local — 2026-12-01T03:43:58Z (ciclo 132: workspaces, append-only)

**session_title:** `flora - RLS Fase 0e: workspaces na transação tenant` · **session_id:** `orch-20261201T0330Z-rls-workspaces`.

### Contexto

Ciclo aberto sobre `dev@1cbcf065f8` (main já ancestral; sem reconciliação). Entrega: Fase 0e do RLS — o slice de workspaces passa a executar sob a transação tenant, avançando a cobertura antes da promoção de policies (ADR-0005/0006). Commit de código `31cf7ce0a7`; branch `feature/132-rls-workspaces`; worktree `.specify/queue/worktrees/rls-workspaces-20261201`.

### Inventário implementado

- Seis handlers de `flora-api/src/routes/workspace.rs` usam `begin_tenant()` com `org_id` de `require_org()`, `reassert()` antes do commit e `finish_tenant_tx` com rollback preservando o erro; associação, papel e workspace rodam no mesmo executor. `WorkspaceService` não é mais chamado por estes handlers.
- `PgWorkspaceRepository` ganhou `find_by_organization_id_in_tx`, `create_in_tx`, `update_in_tx`, `delete_in_tx`; `PgRoleRepository` ganhou `find_by_id_and_organization_in_tx`; SQL/erros idênticos às traits.
- Validação de entrada preservada com `validator` direto em `flora-api` (aresta nova no lock, crate já existente); DTOs, rotas, status e ordem de checagens inalterados.
- Contrato `contract::workspace` estendido com GUC/reassert/drenagem de conexões e cross-org GET/PATCH/DELETE; sem novas funções `db_`, piso `workspace=3`.
- `specs/132-rls-workspaces/spec.md`, `test-roadmap.md`, `evidence.md`, `validate.md` e `release.md` do ciclo.

### Evidência confirmada `[EV]`

`cargo fmt --all -- --check` RC 0; `cargo clippy --workspace --all-targets -- -D warnings` RC 0 após refatorar o contrato (1ª execução: `too_many_lines` 113/100); `cargo test --workspace` 148 passed/93 ignored RC 0; `contract::workspace::db::db_` 3 passed em PG18.7 descartável (`127.0.0.1:15433/flora_132`); prova RLS: GUC ativo 1/1 (workspaces/roles), sem GUC 0/0, cross-org 0/0, mutação permissiva 1, restaurada 0, GUC vazio pós-commit; `check_gate_integrity.py` PASS 11 legs/92; `cargo deny` RC 0; `git diff --check` RC 0; baseline do DB restaurado.

### Riscos, limitações e rollback

RLS segue inerte em runtime; nenhuma policy/FORCE/credencial/migration alterada. Rollback = `git revert 31cf7ce0a7` (NO FORCE); filtros e `WorkspaceService` permanecem como fronteira primária e para os demais consumidores.

### `[NV]` e o que resta

CI remoto no head do PR, ACR independente, merge em `dev`, atualização do PR #456 (`dev→main`), promoção e deploy: `[NV]` até observação ao vivo. Nenhum merge de `main`, deploy, tag ou force-push por agente.

## Escolha 80/20 e DoD — 2026-12-01T04:12:57Z (RLS Fase 0f: busca, append-only)

**session_title:** `flora - RLS Fase 0f: busca na transação tenant` · **session_id:** `orch-20261201T0412Z-rls-search`.

- **[EV]** Gate de abertura: checkout limpo; 1 worktree, 0 stashes, 0 branches pendentes; `dev=origin/dev=dbf5f758c2`, `main=3a0c5312f6` e `main` ancestral de `dev`; zero PRs para `dev`; PR #456 (`dev→main`, ciclos 131+132) OPEN/CLEAN, único pendente deliberado já escalado. Gate PASS 11 legs/92 em dbf5f758c2. FONTE_FACTORY `8ab377ed`; nada transplantado. Codegraph `Index is up to date`; `docs/architecture/` inexistente (nada a re-finalizar no Archify).
- **[INF]** Bloco 5: `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹` = `4×5×3×4×5 = 1200/3125`. Candidato: `IMPLEMENTAÇÃO` — migrar o slice `search` (1 handler, 3 queries FTS em `state.db_pool`) para `TenantTx`. Consumidor nomeado = membro autenticado que busca mensagens/tarefas/arquivos da própria organização em `GET /api/v1/search`. Avança RLS-01 (Fase 0f). Reprovados: bugs reportados (todos corrigidos/mergeados, nenhum com reprodução aberta), Fase 4 (autorização Tier-4), `rbac`/demais rotas (maiores, próximos incrementos), P3 documentais (REFINAMENTO, fechamento=0).
- **DoD (0.9):** artefato final = `search` executando associação e as três consultas FTS (messages/tasks/files) numa única `TenantTx` derivada de `require_org()`, com `search_pg` recebendo `&mut PgConnection`, `reassert()` antes do commit e rollback preservando o erro; contrato `contract::search` estendido com GUC/reassert/ausência de vazamento via helper, sem novas funções `db_` (piso `search=8`); `validate.md`/`release.md` do ciclo 133. Comando que prova = `cargo test -p flora-tests 'contract::search::db_' -- --ignored --test-threads=1` (8 passed) e `python3 scripts/ci/check_gate_integrity.py` (11 legs / 92 pisos, RC 0). Item do backlog = RLS-01 avança; nenhuma policy/`FORCE` em runtime, nenhum DTO/rota/status alterado.

## Execução e fechamento local — 2026-12-01T04:21:07Z (ciclo 133: busca, append-only)

**session_title:** `flora - RLS Fase 0f: busca na transação tenant` · **session_id:** `orch-20261201T0412Z-rls-search`.

### Contexto

Ciclo aberto sobre `dev@dbf5f758c2` (main ancestral; sem reconciliação). Entrega: Fase 0f do RLS — o handler de busca passa a executar sob a transação tenant, cobrindo as três tabelas FTS antes da promoção de policies (ADR-0005/0006). Commit de código `a68ee3f1ec`; branch `feature/133-rls-search`; worktree `.specify/queue/worktrees/rls-search-20261201`.

### Inventário implementado

- `GET /api/v1/search` abre uma `TenantTx` com `org_id` de `require_org()`; associação via `find_by_user_and_organization_in_tx` (403 "Not a member") e as três consultas FTS (messages/tasks/files) rodam no mesmo executor; `reassert()` antes do commit e `finish_tenant_tx` com rollback preservando o erro.
- `search_pg` passa a receber `&mut PgConnection`; SQL, bindings, ordenação, limite 20/50, normalização de tipos, short-circuit de query vazia, DTO e `source: "postgres"` inalterados.
- Contrato `contract::search` estendido com helper `assert_tenant_guc_bound_and_not_leaked` (GUC, reassert, drenagem de conexões ociosas); sem novas funções `db_`, piso `search=8`.
- `specs/133-rls-search/spec.md`, `test-roadmap.md`, `evidence.md`, `validate.md` e `release.md` do ciclo.

### Evidência confirmada `[EV]`

`cargo fmt --all -- --check` RC 0; `cargo clippy --workspace --all-targets -- -D warnings` RC 0; `cargo test --workspace` 148 passed/93 ignored RC 0; `contract::search::db_` 8 passed em PG18.7 descartável (`127.0.0.1:15433/flora_133`); prova RLS: GUC ativo 1/1/1 (messages/tasks/files), sem GUC 0/0/0, cross-org 0/0/0, mutação permissiva 1, restaurada 0, GUC vazio pós-commit; `check_gate_integrity.py` PASS 11 legs/92; `cargo deny` RC 0; `git diff --check` RC 0; baseline do DB restaurado.

### Riscos, limitações e rollback

RLS segue inerte em runtime; nenhuma policy/FORCE/credencial/migration alterada. Rollback = `git revert a68ee3f1ec` (NO FORCE); filtros da aplicação permanecem como fronteira primária.

### `[NV]` e o que resta

CI remoto no head do PR, ACR independente, merge em `dev`, atualização do PR #456 (`dev→main`), promoção e deploy: `[NV]` até observação ao vivo. Nenhum merge de `main`, deploy, tag ou force-push por agente.

## Execução e fechamento local — 2026-12-01T05:55Z (ciclo 134: files, append-only)

**session_title:** `flora - RLS Fase 0g: files na transação tenant` · **session_id:** `orch-20261201T0520Z-rls-files` · **Base:** `feffadb9c3` · **Branch:** `feature/134-rls-files` · **Worktree:** `.specify/queue/worktrees/rls-files-20261201` · **Commit de código:** `e882ec6b6f`.

### Contexto

Ciclo aberto sobre `dev@feffadb9c3`; PR #460 (`dev→main`, ciclo 133) permanece OPEN/CLEAN e escalado, não mesclado por agente. Entrega: Fase 0g do RLS — os seis handlers de arquivos passam a executar membership, workspace guard e operações de banco na `TenantTx`; upload separa staging de bytes (fora da transação) da persistência de metadata/quota (transação curta).

### Inventário implementado

- `flora-api/src/routes/files.rs`: `get`, `download`, `delete`, `list`, `upload` metadata e `upload` multipart usam `begin_tenant`, `ensure_member_in_tx`, `ensure_workspace_in_org_in_tx` e `finish_tenant_tx`; multipart faz `stage_upload` fora da tx e `persist_staged_upload_in_tx` na tx curta, com cleanup best-effort.
- `flora-core/src/repositories/file_repository.rs`: `find_by_id_in_tx`, `find_by_workspace_id_in_tx`, `create_with_quota_in_tx`, `soft_delete_in_tx`; quota advisory locks preservados no executor tenant.
- `flora-core/src/services/file_service.rs`: `StagedUpload`, `stage_upload`, `persist_staged_upload_in_tx`, `create_file_in_tx`, `get_file_in_tx`, `list_files_in_tx`, `delete_file_in_tx`; métodos antigos preservados para outros callers.
- Contrato `contract::files` estendido com `assert_tenant_guc_bound_and_not_leaked`; sem novas funções `db_` e piso `files=8`.
- `specs/134-rls-files/*`, `.specify/assessments/134-rls-files/*`, `.specify/validations/134-rls-files/*`, `.specify/releases/134-rls-files/*`.

### Evidência confirmada `[EV]`

`cargo fmt --all -- --check` RC 0; `cargo clippy --workspace --all-targets -- -D warnings` RC 0; `cargo deny check bans licenses sources` RC 0; `cargo test --workspace` 148 passed / 0 failed / 92 ignored; `contract::files::db_` 8 passed; `check_gate_integrity.py` PASS 11 legs/92; prova RLS descartável (GUC A 1/1, sem GUC 0, GUC B 1/0, mutação 1, restaurada 0, pós-commit EMPTY); `git diff --check` RC 0.

### Riscos, limitações e rollback

RLS segue inerte em runtime; nenhuma policy/FORCE/role/credencial/migration alterada. O upload faz duas transações curtas (preflight + write) e nenhuma transação cobre o streaming. Rollback = `git revert e882ec6b6f` (NO FORCE); filtros da aplicação permanecem como fronteira primária.

### `[NV]` e o que resta

CI remoto no head do PR, ACR independente, merge em `dev`, atualização do PR #460 (`dev→main`), promoção e deploy: `[NV]` até observação ao vivo. Nenhum merge de `main`, deploy, tag ou force-push por agente.

### Remediação ACR — 2026-12-01T06:15Z (ciclo 134, append-only)

O ACR independente devolveu `needs_changes` com quatro achados acionáveis. Correções no commit `699dc01fb5`:

- **High**: todo erro pós-staging do multipart passa por um único caminho de cleanup; novo cenário no contrato envia `file` e depois `workspace_id` inválido e verifica 0 blobs órfãos após 422.
- **Medium**: falha de `reassert`/handler faz rollback e remove o staging; falha ambígua de commit mantém os bytes e loga para reconciliação.
- **Medium**: os bytes do delete são removidos somente após o commit do soft-delete (`soft_delete_file_in_tx` retorna metadata; rota chama `delete_stored_file` depois de `finish_tenant_tx`).
- **Low**: membership é checado antes de `workspace_id`/`file` em upload/list, preservando o 403 anterior para não-membros.
- **Info**: removido `upload_file_in_tx` sem callers; SemVer do release explicitamente documental; helper de GUC do pool é complementar à prova `psql` (vi).

Reexecução: `fmt`/`clippy`/`deny` RC 0; `cargo test --workspace` 148 passed / 0 failed / 92 ignored; `contract::files::db_` 8 passed / 0 failed; gate PASS 11 legs / 92. CI remoto/ACR/merge/promoção seguem `[NV]`.

## Escolha 80/20 e DoD — 2026-12-01T05:45Z (Ciclo 135: Gerador CSPRNG de senhas fortes e provisionamento local, append-only)

**session_title:** `flora - gerador CSPRNG de senhas fortes e provisionamento local de membros` · **session_id:** `orch-20261201-lightsout-135`.

- **[EV]** Gate de abertura v4.9: checkout `dev=github/dev=feffadb9c3`, `github/main=937a02094f` (`main` ancestral de `dev`, RC 0); 0 PRs para `dev`; PR [#460](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/460) (`dev→main`) `OPEN`/`CLEAN` com 4 required verdes — não mesclar (`0.7`), mantido na fila SWE; 0 stashes; 1 arquivo sujo herdado (`AGENTS.md`, consolidado no ciclo 135); `FONTE_FACTORY=606d032c`; `check_gate_integrity.py` PASS (`11 legs / 92 total`).
- **[INF]** Bloco 5: `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹` = `5×5×5×4×4 = 2000/3125` + imposição explícita de `GO` pelo SWE qualificada em R1 (`135-password-generator`). Candidato: `IMPLEMENTAÇÃO` — gerador CSPRNG (`crypto.getRandomValues`, sampling sem viés por rejeição de byte e candidato inteiro, formato `xxxxxx-xxxxxx-xxxxxx-xxxxxx`, ~142,9 bits, zero homóglifos `0O1lI` e sem `$`/aspas) acionável no Bootstrap (`(auth)/+page.svelte`) e em Configurações/Membros (`MemberManager.svelte`), somado ao provisionamento atômico opcional (`display_name` + `password`) em `POST /api/v1/roles/members` sob `TenantTx` com bloqueio anti-takeover `409 Conflict`. Consumidor nomeado = operador realizando o First Seed Bootstrap ou admin da organização provisionando usuário local em `/settings`.
- **DoD (0.9):** artefatos finais = `POST /api/v1/roles/members` com provisionamento local atômico + anti-takeover `409` + debug redacted em `flora-api/src/routes/rbac.rs`, contrato `db_add_member_provisions_new_local_user_and_rejects_password_on_existing_user` (`rbac: 5 -> 6`, `93` total), `passwordGenerator.ts` + `PasswordGeneratorField.svelte` + integrações em Bootstrap e `MemberManager.svelte`, Passo 11 E2E (incl. `POST /api/v1/auth/password/login` 200 OK e WCAG 2.2 AA), 8 capturas Before/After em Gist público, `AGENTS.md` consolidado e artefatos SDD R1/R4/R6/R7. Comandos que provam = `cargo test -p flora-tests 'contract::rbac::db::db_' -- --ignored --test-threads=1` (`6 passed`), `python3 scripts/ci/check_gate_integrity.py` (`93 total`), `bun run test:unit -- --run --project server` e `bun run test:e2e`. Item do backlog = `BF-PG-01` passa a `fechado`.


## Execução e fechamento local — 2026-12-01T07:22Z (Ciclo 135: Gerador CSPRNG de Senhas Fortes, append-only)

**session_title:** `flora - gerador CSPRNG de senhas fortes e provisionamento local de membros` · **session_id:** `orch-20261201-lightsout-135`.

- **[EV]** `T-001` (`#462`): `AddMemberRequest` estendido com `display_name`/`password` (`Debug` redacted), `provision_new_member_user_in_tx` (`PasswordService::validate_password` + Argon2id + `TenantTx` + `409` anti-takeover), `contract::rbac::db::db_` `6 passed; 0 failed`, `check_gate_integrity.py` `PASS (11 legs / 93 total)`, `AGENTS.md` herdado e consolidado.
- **[EV]** `T-002` / `T-003` (`#463`, `#464`): `passwordGenerator.ts` (`crypto.getRandomValues` + *rejection sampling* duplo, ~142,9 bits), `PasswordGeneratorField.svelte`, `(auth)/+page.svelte` (Bootstrap `<form>`), `MemberManager.svelte` (`#member-create-account`), Vitest `23/23` (`94/94`), `svelte-check` 0/0, `prettier`/`eslint` 0, `build` ok, `bun run test:e2e` **`4 passed (32.2s)`** com `18/18` WCAG 2.2 AA `sem achados`, `POST /api/v1/auth/password/login` `200 OK`, e 8 capturas Before/After publicadas em Gist público (`https://gist.github.com/lfgranja/ea4a25bcf33d0f407cfa60143f7b7706`, `HTTP 200` em 8/8).
- **[EV]** `T-004` (`#465`): SDD completo (`specs/135-password-generator/*`, `.specify/assessments/135-password-generator/*`, `.specify/validations/135-password-generator/*`, `.specify/releases/135-password-generator/release.md` `0.20.0 -> 0.21.0`) e `docs/governance/2026-12-01-135-briefing-compreensao.md`. Item `BF-PG-01` -> **`fechado`**.
- **[NV]** CI remoto, ACR independente, merge em `dev`, promoção `dev -> main` e deploy.
## Escolha 80/20 e DoD — 2026-12-01T07:52Z (Ciclo 136: RLS Fase 0h — rbac e hitl na transação tenant, append-only)

**session_title:** `flora - RLS Fase 0h: rbac e hitl na transação tenant` · **session_id:** `orch-20261201-lightsout-136`.

- **[EV]** Gate de abertura v4.9: `dev=github/dev=ce99053d95` (após merge do PR #466), `github/main=937a02094f` (`main` ancestral de `dev`), working tree raiz limpo; `check_gate_integrity.py` PASS (`11 legs / 93 total`).
- **[INF]** Bloco 5: `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹` = `5×5×5×4×4 = 2000/3125`. Candidato: `IMPLEMENTAÇÃO` — migrar todos os 9 handlers de `rbac.rs` e `require_hitl_operator` de `hitl.rs` para `TenantTx` única por requisição (`#467..#469`).
- **DoD (0.9):** `*_in_tx` em `Role`/`Membership`/`Session`/`User` repositories, 9 handlers de `rbac.rs` + `hitl.rs` em `TenantTx` (Argon2id e `HitlReceiptAdapter` fora da transação), `contract::rbac` (`6/6`) e `contract::hitl` (`3/3`) com `assert_tenant_guc_bound_and_not_leaked`, prova PG18 RLS + mutação em `roles`/`memberships` e release documental `0.21.0 -> 0.22.0`.

## Execução e fechamento local — 2026-12-01 (Ciclo 136: RLS Fase 0h — rbac e hitl na transação tenant, append-only)

**session_title:** `flora - RLS Fase 0h: rbac e hitl na transação tenant` · **session_id:** `orch-20261201-lightsout-136`.

- **[EV]** `T-001` (`#467`): adicionados métodos `*_in_tx` em `PgRoleRepository`, `PgMembershipRepository` (incl. `delete_with_role_in_tx`), `PgSessionRepository` e `PgUserRepository`.
- **[EV]** `T-002` (`#468`): todos os 9 handlers de `rbac.rs` e `require_hitl_operator` em `hitl.rs` migrados para `TenantTx` única (`begin_tenant` + `finish_tenant_tx`), mantendo Argon2id (`prepare_member_password`) e `HitlReceiptAdapter::emit` fora da transação e preservando precedência HTTP.
- **[EV]** `T-003` (`#469`): `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo deny`, `cargo test --workspace`, `check_gate_integrity.py` (`PASS`, 11/93), `contract::rbac::db::db_` (`6/6`), `contract::hitl::db::db_` (`3/3`) e prova PG18 descartável (`roles`/`memberships` (i)–(vi), pós-commit `EMPTY`) PASS. Release documental `0.21.0 -> 0.22.0`.
- **[NV]** CI remoto, ACR independente, merge em `dev`, promoção `dev -> main` e deploy.
## Escolha 80/20 e DoD — 2026-12-01T10:35Z (Ciclo 137: Qualificação SpecKit Assess & Hardening UX/WCAG do Gerador de Senhas, append-only)

**session_title:** `flora - qualificacao SpecKit assess e hardening UX/WCAG do gerador de senhas fortes` · **session_id:** `orch-20261201-lightsout-137`.

- **[EV]** Gate de abertura: `dev=github/dev=5f781c3228`, `github/main=f06583ce65` (PR #460 promovido em `main`) reconciliado na branch via merge limpo.
- **[INF]** Bloco 5: qualificação completa do pipeline `/speckit.assess.{intake,research,define,shape,decide}` em `135` e `137` + hardening cirúrgico de anti-lockout no Bootstrap, `PasswordGeneratorField.svelte`, paridade i18n e WCAG 2.2 AA (`#471`, `#472`).
- **DoD (0.9):** 5 arquivos canônicos `/speckit.assess` em `135` e `137`, dossiê de 13 jurisdições/13 concorrentes + `ADOPT/ADAPT/DEFER/AVOID/REJECT`, `canSubmitGeneratedBootstrapPassword`, hardening Svelte 5/WCAG, `bun run check`/`lint`/`test:unit`/`build`/`test:e2e` verdes e release documental `0.22.0 -> 0.23.0`.

## Execução e fechamento local — 2026-12-01 (Ciclo 137: Qualificação SpecKit Assess & Hardening UX/WCAG, append-only)

**session_title:** `flora - qualificacao SpecKit assess e hardening UX/WCAG do gerador de senhas fortes` · **session_id:** `orch-20261201-lightsout-137`.

- **[EV]** `T-001` (`#471`): dossiê multilíngue (13 jurisdições), 13 benchmarks/concorrentes, `npx skills find`/`use`, matriz `ADOPT/ADAPT/DEFER/AVOID/REJECT` e pipeline canônico `/speckit.assess.{intake,research,define,shape,decide}` completo em `135` e `137` (`Verdict: go`).
- **[EV]** `T-002` (`#472`): gate anti-lockout no Bootstrap (`canSubmitGeneratedBootstrapPassword`), hardening em `PasswordGeneratorField.svelte` (`await tick()`, live region persistente, reset `isCopied`, `data-protonpass-ignore`/`data-form-type="other"`), separação i18n `memberPasswordValidation` vs `adminPasswordValidation` e `min-h-screen`.
- **[EV]** `svelte-check` 0/0, `prettier`/`eslint` 0, `vitest --project server` PASS, `bun run build` ok, `bun run test:e2e` **4 passed (50.1s)** + `18/18` WCAG 2.2 AA `sem achados`. Release documental `0.22.0 -> 0.23.0`.
- **[NV]** CI remoto, ACR independente, merge em `dev`, promoção `dev -> main` e deploy.
## Escolha 80/20 e DoD — 2026-12-01T11:16Z (Ciclo 138: Fechamento Fase 0 RLS — org, websocket e select_organization, append-only)

**session_title:** `flora - RLS Fase 0i: websocket, org e select_organization na transação tenant (fechamento Fase 0)` · **session_id:** `orch-20261201-lightsout-138`.

- **[EV]** Gate de abertura: `dev=github/dev=32abb0ad4f`, `github/main=f06583ce65` (`main` ancestral de `dev`), `check_gate_integrity.py` PASS (`11 legs / 93 total`).
- **[INF]** Bloco 5: `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹` = `5×5×5×4×4 = 2000/3125`. Fecha 100% da Fase 0 do `RLS-01` nas rotas `org.rs`, `websocket.rs` e `auth.rs::select_organization` (`#474`, `#475`).
- **DoD (0.9):** `PgOrganizationRepository::{find_by_id_in_tx, create_in_tx}`, `org.rs`/`websocket.rs`/`auth.rs::select_organization` em `TenantTx`, `contract::websocket` (`9/9`), `contract::auth` (`25/25`), prova PG18 nas 9 tabelas tenant diretas + `organizations` e fechamento `RLS-01` Fase 0 (`0.23.0 -> 0.24.0`).

## Execução e fechamento local — 2026-12-01 (Ciclo 138: Fechamento Fase 0 RLS — org, websocket e select_organization, append-only)

**session_title:** `flora - RLS Fase 0i: websocket, org e select_organization na transação tenant (fechamento Fase 0)` · **session_id:** `orch-20261201-lightsout-138`.

- **[EV]** `T-001` (`#474`): `PgOrganizationRepository::{find_by_id_in_tx, create_in_tx}` + migração de `org.rs` (`create_org` atômico, `get_org`, enriquecimento por org em `list_user_orgs`), `websocket.rs` (`validate_channel_ownership`, `persist_ws_message_in_tx`) e `auth.rs::select_organization` para `TenantTx`, mantendo pré-org discovery, revogação de sessão `Uuid::nil()`, Valkey e `users` fora da transação.
- **[EV]** `T-002` (`#475`): `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo deny`, `cargo test --workspace`, `check_gate_integrity.py` (`PASS`, 11/93), `check_deploy_workflows.py --self-test`, `contract::websocket::db_` (`9/9`), `contract::auth::db_` (`25/25`) e prova PG18 descartável (`flora_rls_138`) nas **9 tabelas tenant diretas + `organizations`** (`(i) 10`, `(ii) 0`, `(iii) 0`, `(iv) 1`, `(v) 0`, `(vi) EMPTY`) PASS.
- **[EV]** **Marco `RLS-01` Fase 0 (`TenantTx`) 100% concluído.** Backlog autônomo (`backlog_de_fechamento`) vazio; restam apenas itens Tier 4 / decisão SWE (Fase 4 RLS em runtime per ADR-0004/0006, segredos/webhooks Coolify, Zitadel/Passkeys per ADR-0008, e itens `DEFER` de Fase 2 em `MDMV-Autonoma`). Release documental `0.23.0 -> 0.24.0`.
- **[NV]** CI remoto, ACR independente, merge em `dev`, promoção `dev -> main` e deploy.


## Escolha 80/20 e DoD — 2026-12-01T12:30Z (Ciclo 139: Quadro colaborativo de tarefas por workspace e controles acessíveis WCAG 2.2 AA, append-only)

**session_title:** `flora - quadro colaborativo de tarefas por workspace e controles acessíveis WCAG 2.2 AA (139)` · **session_id:** `orch-20261201T1225Z-139-collaborative-workspace-tasks`.

- **[EV]** Gate de abertura v4.11: `github/dev=2680489c53`, `github/main=e6c3d18e44` (reconciliado via `--ff-only` na branch `feature/139-collaborative-workspace-tasks`), zero PRs abertos, checkout compartilhado limpo, branch `feature/138-rls-select-org` (`650c5f793b`) preservada (`preserved-unmerged`) intacta, `check_gate_integrity.py --remote` PASS (`11 legs / 93 total`), `check_deploy_workflows.py --self-test` PASS, `codegraph status` up to date, `FONTE_FACTORY=33c832bb` (nada transplantado).
- **[INF]** Bloco 5 (`impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador `3125`): escolhido `BF-TASK-01` (`CORREÇÃO` + `IMPLEMENTAÇÃO`, **`5×5×5×4×4 = 2000/3125`**). Evidência em código: `flora-api/src/routes/tasks.rs:189` força `Some(user_id)` em `GET /api/v1/tasks?workspace_id=...`, ocultando tarefas sem responsável e tarefas de colegas; `find_by_assignee_id_in_tx` (`task_repository.rs:129-149`) omite `organization_id` antes do `LIMIT 50`; `get_task`/`update_task`/`delete_task` omitem `find_membership_in_tx`; e `KanbanBoard.svelte:71-76` expõe `role="button" tabindex="0"` sem handler de teclado (WCAG 2.2 SC 2.5.7) nem controles de atribuição/exclusão. Alternativas ranqueadas para próximos ciclos: `BF-ORG-01` (`1280/3125`), `BF-RLS-02` (`720/3125`), `BF-06` (`720/3125`), `BF-CHAT-01` (`720/3125`); `BF-05` (RLS DDL runtime) e `BF-STAGE-01` permanecem bloqueados por decisão Tier-4/SWE.
- **DoD (0.9):** artefato final = `GET /api/v1/tasks?workspace_id=<uuid>` retornando todas as tarefas ativas do workspace na organização da sessão com `assignee_name` enriquecido em `TenantTx` e filtro opcional `?assignee_id=<uuid>` validado na org, `find_by_assignee_id_in_tx` escopado por `organization_id` no SQL, `find_membership_in_tx` em todos os 5 handlers de tarefas, contrato DB `db_task_workspace_list_includes_unassigned_and_teammate_tasks` (`tasks: 7 -> 8`, `94 total`), e controles Svelte 5 em `/tasks` + `KanbanBoard.svelte` para transição de status sem arraste (WCAG 2.2 SC 2.5.7), seleção/filtro de responsável e exclusão com confirmação inline. Consumidor nomeado = membros autenticados (inclusive usuários de teclado/leitor de tela) colaborando em `/tasks` e consumindo `/api/v1/tasks`. Comandos que provam = `cargo test -p flora-tests 'contract::tasks::db::db_' -- --ignored --test-threads=1` (`8 passed`), `python3 scripts/ci/check_gate_integrity.py` (`PASS`, `94 total`), `bun run check && bun run lint && bun run test:unit -- --run --project server && bun run build`, e `bun run test:e2e` (`4 passed`, `0` achados WCAG 2.2 AA). Item do backlog = `BF-TASK-01` -> `fechado`.

## Estado verificado — 2026-12-01 (ciclo 139; append-only)

- `[EV]` Ciclo 139 (`139-collaborative-workspace-tasks`) fecha `BF-TASK-01`: `GET /api/v1/tasks?workspace_id=` lista todas as tarefas ativas do workspace (com `assignee_name`, filtro `assignee_id` opcional); `/tasks` ganha seletor de status sem arraste (WCAG 2.2 SC 2.5.7), responsável, filtro e exclusão confirmada.
- `[EV]` Local: contratos `tasks 8/8`, `notifications 6/6`, `check_gate_integrity.py` 11 legs / 94 total, Vitest server 100 testes, Playwright Chromium 4 passed com 0 achados WCAG 2.2 AA. Evidência: `.specify/validations/139-collaborative-workspace-tasks/evidence.md`.
- `[EV]` Contagens por `find`: assessments=117, specs=124, validations=134, releases=120.
- `[NV]` CI remoto no head do PR, ACR independente e promoção `dev -> main`.
- Release proposta `0.24.0 -> 0.25.0` (documental; bump/tag ficam com o SWE).

## Escolha 80/20 e DoD — 2026-12-01T14:52Z (Ciclo 140: endurecimento do quadro de tarefas, append-only)

**session_title:** `flora - endurecimento do quadro de tarefas (140)` · **session_id:** `orch-20261201T1448Z-140-task-board-hardening`.

- **[EV]** Gate de abertura: `github/dev=origin/dev=12c39da0fc`, `github/main=176cf4a313` (merge humano do PR #484; `dev` ancestral de `main`, `main` **não** ancestral de `dev` → reconciliação `main -> dev` antes de nova promoção), zero PRs abertos para `dev`/`main`, 1 worktree, 0 stashes. Checkout compartilhado em `feature/landing-page@31858dcee2` (3 commits locais de autoria humana, sem ledger/remoto) classificado como **desconhecido → preservado, não herdado**; `feature/138-rls-select-org@650c5f793b` permanece `preserved-unmerged`. `FONTE_FACTORY=33c832bb`; nada transplantado.
- **[EV]** Baseline: `check_gate_integrity.py` PASS (11 legs / 94 total), `check_deploy_workflows.py` disponível; SDD por `find`: specs=125, assessments=117, validations=134, releases=120, bugs=9, research=151, adr=8.
- **[INF]** Bloco 5 (`impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador `3125`): escolhido `140-task-board-hardening` (`CORREÇÃO`, **`3×5×3×4×5 = 900/3125`**). Candidatos descartados/adiados: rate limiting por IP/proxy e `x-user-id` (`5 4 3 3 2 = 360`, exige decisão de topologia Cloudflare→Coolify), 403-vs-404 cross-org (decisão de produto), E2E de falha forçada de `PATCH`, tema escuro (capacidade).
- **[EV]** Evidência dos quatro defeitos (ACR 139): `tasks.rs` enriquece `assignee_name` via `find_by_ids_in_tx` sem `memberships`; `KanbanBoard.svelte` não aguarda o callback do select; `resolveAssigneeLabel` devolve UUID cru; exclusão não devolve foco e banners não são regiões vivas.
- **DoD (0.9):** artefato final = `assignee_name` escopado por membership da organização em `GET /api/v1/tasks`, `GET /api/v1/tasks/{id}`, `POST` e `PATCH` (nome `null` para atribuição cross-org legada, `assignee_id` preservado), contrato PG18 `db_task_list_hides_cross_org_assignee_name` (`tasks 8 -> 9`, `95` total) em lockstep, e UI `/tasks` com selects que voltam ao valor persistido em falha de `PATCH`, rótulos sem UUID e foco devolvido no fluxo de exclusão. Consumidor nomeado = membro autenticado do workspace usando `/tasks` (incluindo usuário de teclado/leitor de tela). Comandos que provam = `cargo test -p flora-tests 'contract::tasks::db::db_' -- --ignored --test-threads=1` (`9 passed`), `python3 scripts/ci/check_gate_integrity.py` (`95 total`), `bun run test:unit -- --run --project server`, `bun run test:e2e` (`0` achados WCAG 2.2 AA). Item do backlog que passa a `fechado`: `BF-TASK-02` (achados ACR 139).

## Fechamento do ciclo 140 — 2026-12-01T16:30Z (append-only)

**session_title:** `flora - endurecimento do quadro de tarefas (140)` · **session_id:** `orch-20261201T1448Z-140-task-board-hardening`.

- **[EV]** PR [#488](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/488) (`feature/140-task-board-hardening`, head `fdb94de913`) MERGED em `dev` em `13af3f8495` (2026-12-01T16:02:32Z) com os quatro required contexts SUCCESS no head exato (`frontend-build` 46684610774, `rust-build`/`db-tests` 46684611528, `dependency-review` 46684690716) e advisories `e2e-browser`/`supply-chain-vet` verdes; issues #485–#487 fechadas.
- **[EV]** Gates locais no branch final: `fmt`/`clippy`/`deny` RC 0; `cargo test --workspace` 148 passed / 95 ignored; contrato `contract::tasks::db::db_` 9 passed; `check_gate_integrity.py` PASS (11 legs / 95); `check_deploy_workflows.py` + `--self-test` PASS; frontend `check` 0/0, `lint` limpo, Vitest server 24 arquivos / 106 testes, `build` ok; E2E 4 passed (2.9m) com 20 pontos WCAG 2.2 AA sem achados.
- **[EV]** ACR independente em duas rodadas (`ACR140TaskBoard`, `ACR140Round2`): `Verdict: correct` sem blockers; três achados da rodada 1 corrigidos e confirmados na rodada 2.
- **[EV]** Reconciliação de topologia PR [#489](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/489) (merge-only, árvore idêntica a `dev`) MERGED em `e9d0e6c67b`; `main` (`176cf4a313`) passou a ser ancestral de `dev`.
- **[EV]** Promoção PR [#490](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/490) (`dev -> main`) aberta e escalada ao SWE com pacote completo; nenhum agente mesclou `main`, deployou, force-pushou ou alterou proteções.
- **[NV]** Merge de #490 em `main`, deploy automático de produção, efeitos pós-deploy e tag `0.25.1`.
- Release documental `0.25.0 -> 0.25.1`; itens fechados: `BF-TASK-02` (achados ACR 139). Backlog remanescente: 403-vs-404 cross-org (produto), rate limiting por IP/proxy (topologia), advisories do ACR 140.

## Escolha 80/20 e DoD — 2026-12-01T17:25Z (Ciclo 141: mensagens do próprio autor e autoria escopada, append-only)

**session_title:** `flora - gestão de mensagens do próprio autor e autoria escopada à organização (141)` · **session_id:** `orch-20261201T1725Z-141-chat-ownership`.

- **[EV]** Gate de abertura: `github/dev=020766b719`, `github/main=176cf4a313` (`main` ancestral de `dev`); PR [#490](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/490) `dev -> main` OPEN/CLEAN aguardando o SWE (não mesclado por agente); zero PRs para `dev`; 1 worktree (checkout compartilhado em `feature/landing-page@48738a0ad4`, trabalho humano `desconhecido`, preservado), 0 stashes; `feature/138-rls-select-org` (`preserved-unmerged`) intacta; `FONTE_FACTORY=1d481c67`.
- **[EV]** Baseline por `find`: specs=126, assessments=118, validations=135, releases=121, bugs=9, research=151; `check_gate_integrity.py` disponível (piso `messaging 5`, total 95).
- **[EV]** Defeitos: `channels.rs` expõe `PATCH`/`DELETE` de mensagem do autor e o WS entrega `MessageUpdated`/`MessageDeleted`, mas `ChatLayout.svelte` só tem `sendMessage`; `is_edited` nunca é mapeado/renderizado (`mappers.ts`); `enrich_messages`/`enrich_single_message` usam `find_by_ids`/`find_by_id` **fora da `TenantTx` e sem `memberships`** (vazamento de `display_name` cross-org legado).
- **[INF]** Bloco 5 (`impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador `3125`): escolhido `141-chat-ownership` (`IMPLEMENTAÇÃO` + `CORREÇÃO`, **`4×5×3×4×4 = 960/3125`**). Descartados/adiados: rate limiting por IP/proxy (`5 4 3 3 2`, topologia), 403-vs-404 cross-org (produto), advisories do ACR 140 (baixo impacto), RLS runtime (autorização SE), backup/restore em 2vCPU (capacidade).
- **DoD (0.9):** artefato final = autor edita e exclui a própria mensagem em `/channels` (edição inline com `PATCH`, exclusão com confirmação e `DELETE`, selo "editada" de `is_edited`, foco devolvido e regiões vivas; outros autores sem controles), e autoria de mensagens escopada por `memberships` da organização dentro da `TenantTx` (`sender_name`/`sender_avatar_url` nulos para `sender_id` cross-org legado, `sender_id` preservado), com contrato `db_messages_hide_cross_org_sender_name` (`messaging 5 -> 6`, `96` total) em lockstep. Consumidor nomeado = membro de canal corporativo que escreve no chat (corrigir/apagar a própria mensagem) e quem lê o canal (metadado de autor restrito à organização). Comandos que provam = `cargo test -p flora-tests 'contract::messaging::db_' -- --ignored --test-threads=1` (`6 passed`), `python3 scripts/ci/check_gate_integrity.py` (`96 total`), `bun run test:unit -- --run --project server`, `bun run test:e2e` (editar → selo → excluir, `0` achados WCAG 2.2 AA). Itens do backlog que passam a `fechado`: `BF-CHAT-01` (paridade de edição/exclusão) e `BF-CHAT-02` (autoria escopada à organização).

## Fechamento do ciclo 141 — 2026-12-01T23:26Z (append-only)

**session_title:** `flora - gestão de mensagens do próprio autor e autoria escopada à organização (141)` · **session_id:** `orch-20261201T1725Z-141-chat-ownership`.

- **[EV]** PR [#495](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/495) (`feature/141-chat-ownership`, head `25f70c22`) MERGED em `dev` em `fb1e7e469f` com os quatro required contexts SUCCESS no head exato (`frontend-build` 46768526921, `rust-build`/`db-tests` 46768526656, `dependency-review` 46768526656) e advisories `e2e-browser`/`supply-chain-vet` verdes; issues #492–#494 fechadas.
- **[EV]** Gates locais no branch final: `fmt`/`clippy -D warnings`/`deny` RC 0; `cargo test -p flora-core -p flora-api -p flora-tests` 93 passed / 96 ignored; contrato `contract::messaging::db_` 6 passed; `check_gate_integrity.py` PASS (11 legs / 96); `check_deploy_workflows.py` + `--self-test` PASS; frontend `check` 0/0, `lint` limpo, Vitest server 25 arquivos / 111 testes, `build` ok; sonda focada em navegador real 8/8 com capturas (`03b-chat-edited.png`, `03c-chat-deleted.png`) e `WCAG 2.2 AA em /channels: sem achados`.
- **[EV]** ACR independente em duas rodadas (`ACR141ChatOwnership`, `ACR141Round2`): `Verdict: correct` sem blockers; as duas lacunas de requisito (região viva de sucesso, selo em respostas de thread) e cinco advisories foram corrigidos e reconfirmados.
- **[EV]** PR [#490](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/490) (`dev -> main`, ciclo 140) foi mesclado pelo SWE em `d104310b44` durante este ciclo; a reconciliação de topologia foi aberta como PR [#496](https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/496) (dev era ancestral de main; o merge devolve `main` como ancestral de `dev` e leva esta nota).
- **[NV]** Promoção `dev -> main` do ciclo 141, deploy automático de produção, efeitos pós-deploy e tag `0.25.2`.
- Release documental `0.25.1 -> 0.25.2`; itens fechados: `BF-CHAT-01` (paridade de edição/exclusão no chat) e `BF-CHAT-02` (autoria escopada à organização). Backlog remanescente: rate limiting por IP/proxy (topologia), 403-vs-404 cross-org (produto), advisories do ACR 141.

## Escolha 80/20 e DoD — 2026-12-02T02:4xZ (Ciclo 143: respostas órfãs de thread, append-only)

**session_title:** `flora - respostas de thread visíveis após exclusão do pai (143)` · **session_id:** `orch-20261202T0240Z-143-orphan-replies`.

- **[EV]** Gate de abertura: `github/dev=e866d69067` (após reconciliação #503), `github/main=2b6bc85dfc` (ancestral de dev), PR #504 `dev -> main` (ciclo 142, landing) OPEN/CLEAN aguardando o SWE; zero PRs para `dev`; checkout compartilhado em `dev`; 0 stashes; branches obsoletas (`feature/landing-page`, `feature/138-rls-select-org`) apagadas com manifesto.
- **[INF]** Bloco 5 (`impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador `3125`): escolhido `143-orphan-replies` (`CORREÇÃO`, **`3×5×3×5×5 = 1125/3125`**) — fecha o P2 do `ACRPromo141` (excluir o pai esconde respostas ainda persistidas) e o drift documental do ciclo 141. Adiados: gestão de respostas (edição/exclusão na UI), cascata/`409` no backend, rate limiting (topologia), 403-vs-404 (produto).
- **DoD (0.9):** artefato final = helper `partitionThreadMessages` + seção “Respostas a mensagens excluídas” em `/channels` (respostas cujo pai não está no store continuam visíveis com autor, horário, selo `editada` e conteúdo), com teste Vitest do helper e sonda de navegador (pai + resposta → excluir pai → resposta visível, axe sem achados, captura); drift do 141 corrigido (`evidence.md`/`converge.md` 110 → 111; `plan.md` id de foco). Consumidor nomeado = membro do canal que lê threads após a exclusão do pai. Comandos que provam = `bun run test:unit -- --run --project server` e sonda focada; item do backlog que passa a `fechado`: `BF-CHAT-03`.


## Resultado do ciclo 143 - 2026-12-02T03:5xZ (respostas órfãs + correções do ACR 142)

**session_title:** `flora - respostas de thread visíveis após exclusão do pai (143)`

- **Implementado**: `partitionThreadMessages` (`apps/frontend/src/lib/utils/threadMessages.ts`), integração no `ChatLayout` com seção `#orphan-replies`, chaves i18n `chat.orphanRepliesTitle`/`chat.orphanRepliesHint`, 6 testes Vitest.
- **Correções herdadas do ACR de promoção (142)**: `app.html` com fallback `<title>Flora</title>` **depois** de `%sveltekit.head%` (antes, `document.title` em `/` era `Flora`); `release.md` do 142 corrigido para rollback em `main`; nota de correção no `evidence.md` do 142.
- **Drift 141**: `110 -> 111` testes e `#message-action-<id>` corrigidos em `evidence.md`/`converge.md`/`plan.md`.
- **Evidência**: `.specify/validations/143-orphan-replies/evidence.md` (sonda Playwright 9/9 PASS; check 0/0; eslint limpo; unit 26 files / 117 tests; build ok). Captura versionada em `.specify/validations/143-orphan-replies/captures/orphan-replies.png`.
- **Gates**: locais verdes; CI/PR/merge/promoção remotos `[NV]` até observação ao vivo.
- **DoD**: `IMPLEMENTAÇÃO`/`CORREÇÃO` - comportamento observável mudou (resposta continua visível) e o defeito do título foi reproduzido e corrigido com sonda.


## Ciclo 144 - 2026-12-02 (títulos por rota + mailto com destinatário)

**session_title:** `flora - títulos por rota e mailto com destinatário (144)`

- **Decisão 80/20**: `CORREÇÃO` (advisories A1/A4/A5 do ACR de promoção #510) — impacto em todas as rotas (aba/SEO) e CTAs de email; fechamento alto, risco baixo.
- **Implementado**: fallback `<title>Flora</title>` removido de `app.html`; `<title>` próprio nas 11 rotas (`Canais`, `Tarefas`, `Arquivos`, `Notificações`, `Configurações`, `Mensagens diretas`, `Selecionar organização`, `Entrar`, `Autenticando`, `Demonstração`, `Playwright`); `mailto:contato@mdmv.com.br` nos três CTAs; assertions `toHaveTitle` no `seed-flow` incluindo `/login` -> `/` deslogado.
- **Evidência**: sonda Playwright 30/30 (SSR de 12 rotas, navegação client-side, mailto, axe); check 0/0; eslint limpo; unit 117; build ok. `.specify/validations/144-route-titles/evidence.md`.
- **Gates remotos**: `[NV]` até observação no PR.
- **DoD**: abas passam a refletir cada rota no SSR e na navegação client-side; CTAs abrem email endereçado.


## Ciclo 145 - 2026-12-02 (pai de thread validado)

**session_title:** `flora - validação do pai de thread (145)`

- **Decisão 80/20**: `CORREÇÃO` (integridade multi-tenant): `post_message` aceitava `thread_id` de outra organização/canal, de mensagem excluída ou de outra resposta; o insert cross-tenant funcionava como oráculo de existência e deixava threads órfãs.
- **Implementado**: helper `validate_thread_parent_in_tx` usado por `post_message` e `persist_ws_message_in_tx` (`INVALID_THREAD`), 5 contratos DB em `contract::messaging`, piso `messaging 6 -> 11` (`rust.yml` + `check_gate_integrity.py`), contagem 96 -> 101 em `AGENTS.md` (duas seções).
- **Evidência**: 5/5 novos contratos, leg messaging 11/11, gate PASS 101, fmt/clippy ok. `.specify/validations/145-thread-parent-guard/evidence.md`.
- **Gates remotos**: `[NV]` até observação no PR.
- **DoD**: respostas inválidas retornam 422 sem criar linha; fluxo válido segue 201.

## Ciclo 146 - 2026-12-02 (DMs 1:1 - fatia REST)

**session_title:** `flora - DMs 1:1 por organização, fatia REST (146)` · **session_id:** `orch-20261202T-146-dms`.

- **Decisão 80/20**: `IMPLEMENTACAO` — item P0 "DMs básicos" do `OBJETIVO.md`; hoje `/dms` só declara indisponibilidade. Consumer nomeado: membros da organização que precisam conversar em privado e a página `/dms`. Fecha listagem, criação idempotente, envio e leitura de DMs; realtime/anexos/não lidos ficam fora da fatia.
- **DoD**: artefato final = criar DM entre dois usuários da mesma organização, enviar e ler mensagens de forma isolada por organização, com `/dms` utilizável; provas = 6 contratos DB (`contract::dms::db_`: criação idempotente, escopo por participante, envio+listagem, self/não-membro rejeitados, não-participante 403, conteúdo >10k rejeitado), piso `dms 6` e gate total `107`, sonda de navegador com Alice/Bob + `axe` em `/dms`, e gates de frontend (`check`/`lint`/`unit`/`build`).
- **Classificação**: `IMPLEMENTACAO` (funcionalidade nova com isolamento multi-tenant e UI).
- **Gates remotos**: `[NV]` até observação ao vivo no PR.
- **Rollback**: revert do merge em `dev`.

## Ciclo 148 - 2026-12-03 (navegação de DMs)

**session_title:** `flora - mensagens diretas na navegação (148)` · **session_id:** `orch-20261203T-148-dms-navigation`.

- **Decisão 80/20**: `IMPLEMENTACAO` — `impacto 3 × confiança 5 × fechamento 3 × esforço⁻¹ 5 × risco⁻¹ 5 = 1125/3125`. Candidato escolhido: expor `/dms` na sidebar autenticada. Consumidor nomeado: membro autenticado da organização que usa o shell. Fecha o item B6.1 do backlog de fechamento (descoberta de DMs); realtime/não lidos/edição/exclusão/anexos permanecem fora.
- **DoD**: sidebar expandida mostra "Mensagens diretas" com `href="/dms"` após Arquivos e antes de Notificações; colapsada mantém nome acessível; clique navega para `/dms` e o heading nível 1 aparece; smoke e2e + axe WCAG 2.2 AA em `/dms` sem achados novos; nenhum arquivo Rust/API/migration/i18n alterado.
- **Provas**: `bun run check`, `bun run lint`, `bun run test:unit -- --run --project server`, `bun run build`, Playwright alvo com Postgres 18 limpo, `check_gate_integrity.py` e required checks remotos no head exato.
- **Classificação**: `IMPLEMENTACAO` (UI aditiva, sem contrato de backend).
- **Gates remotos**: `[NV]` até observação ao vivo no PR.
- **Rollback**: revert do merge em `dev`.

## Ciclo 149 - 2026-12-03 (rascunho de DM entre conversas)

**session_title:** `flora - rascunho de DM não vaza entre conversas (149)` · **session_id:** `orch-20261203T-149-dm-draft-reset`.

- **Decisão 80/20**: `CORRECAO` — `impacto 3 × confiança 5 × fechamento 3 × esforço⁻¹ 5 × risco⁻¹ 5 = 1125/3125`. Bug: `draft` sobrevivia a `selectConversation`/`openConversation`/auto-select de `refresh`, permitindo enviar texto digitado para o peer A ao peer B. Consumidor: membro autenticado que usa DMs. Fecha o item B6.4 (rascunho vazando entre conversas); realtime/não lidos/edição/exclusão seguem fora.
- **DoD**: trocar ou abrir outra conversa limpa o composer; no-op da mesma conversa e envio falho preservam o rascunho; e2e cobre open path (Bob→Carol), click path (Carol→Bob) e same-conversation (Bob re-click); axe no estado selecionado sem achados; sem backend.
- **Provas**: `check` 4920/0, `lint` limpo, unit 117, build ok, Playwright **4 passed (3.1m)**, `WCAG 2.2 AA em /dms (conversation selected): sem achados`, gate 12/107, deploy contract e `cargo fmt` exit 0.
- **ACR**: r1 `needs_changes` (click/same-conversation não exercitados); corrigido com fills antes dos cliques; r2 `correct`, sem blockers; falha de envio permanece verificada por inspeção.
- **Classificação**: `CORRECAO` (UI, sem contrato de backend).
- **Gates remotos**: `[NV]` até observação ao vivo no PR.
- **Rollback**: revert do merge em `dev`.

## Ciclo 150 - 2026-12-03 (edição/exclusão de DMs pelo autor)

**session_title:** `flora - edição e exclusão de DMs pelo autor (150)` · **session_id:** `orch-20261203T-150-dm-edit-delete`.

- **Decisão 80/20**: `IMPLEMENTACAO` — `impacto 4 × confiança 4 × fechamento 4 × esforço⁻¹ 2 × risco⁻¹ 3 = 384/3125`. Fecha B6.3 (paridade de edição/exclusão em DMs) com consumidor nomeado (autor da mensagem) e comportamento observável. Fora: realtime, não lidos, anexos, DMs em grupo, soft delete/tombstone.
- **DoD**: `PATCH`/`DELETE /api/v1/dms/{conversation_id}/messages/{message_id}`; autor-only; não-participante 403; mensagem fora da conversa 404; edição 1..10000 com `updated_at`; hard delete 204; UI com ações do autor, edição inline, confirmação e selo “editada”; 5 contratos DB, floor `dms 6->11`/total `107->112`; e2e enviar→editar→selo→excluir.
- **Provas**: `cargo fmt` 0; clippy 0; workspace 148 passed/113 ignored; dms 11/11; full DB 112/112; frontend check 0/0, lint limpo, unit 117, build ok; Playwright **4 passed (4.7m)**, `/dms (message actions)` sem achados; gate 12/112; deploy contract PASS.
- **ACR**: r1 `needs_changes` (corrida de exclusão, verbos negativos/10.000 e estado vazio e2e); corrigido; r2 `correct`, sem blockers; P3 (preview stale após early return) aceito.
- **Classificação**: `IMPLEMENTACAO` (backend + UI, sem migration).
- **Gates remotos**: `[NV]` até observação ao vivo no PR.
- **Rollback**: revert do merge em `dev`.

## Ciclo 151 - 2026-12-04 (não lidos em DMs)

**session_title:** `flora - não lidos em DMs (151)` · **session_id:** `orch-20261204T-151-dm-unread`.

- **Decisão 80/20**: `IMPLEMENTACAO` — `impacto 3 × confiança 4 × fechamento 3 × esforço⁻¹ 3 × risco⁻¹ 3 = 324/3125`. Fecha o item “não lidos” do ROADMAP para DMs 1:1, com consumidor nomeado (membro autenticado com mensagens não lidas) e comportamento observável no badge e na marcação de leitura. Fora: realtime, anexos, DMs em grupo, push/e-mail.
- **DoD**: migração aditiva de leitura por participante; `GET /api/v1/dms` retorna `unread_count` por conversa (apenas mensagens do peer, nunca as próprias); `POST /api/v1/dms/{id}/read` marca leitura só para o ator e zera o contador dele; não-participante 403 e conversa fora da org 404; UI mostra badge por conversa e o remove ao abrir; e2e com mensagem do Bob comprova 1 -> 0; contratos DB novos e floors `dms 11->17`/total `112->118`; evidência/validate/release.
- **Classificação**: `IMPLEMENTACAO` (migração aditiva + backend + UI).
- **Gates remotos**: `[NV]` até observação ao vivo no PR.
- **Rollback**: revert do merge em `dev`; a migração é aditiva e pode ser revertida com a versão anterior sem perda de mensagens.
- **Provas locais**: fmt 0; clippy 0; workspace 148/119; dms 17/17; full DB 118/118; gate 12/118; deploy contract PASS; frontend check 0/0, lint, unit 117, build; Playwright 2 passed (9.8m), axe `/dms (unread badge)` sem achados.
- **ACR**: `ACR151` r1 `correct`, sem blockers; advisory P3 de `aria-label` em span sem role e risco de watermark em corrida, aceitos como não bloqueantes.

## Ciclo 152 - 2026-12-04 (total de não lidos na navegação)

**session_title:** `flora - total de não lidos na navegação (152)` · **session_id:** `orch-20261204T-152-dm-nav-unread`.

- **Decisão 80/20**: `IMPLEMENTACAO` — `impacto 3 × confiança 5 × fechamento 3 × esforço⁻¹ 4 × risco⁻¹ 5 = 900/3125`. Fecha a lacuna de descoberta de DMs não lidas fora de `/dms`, com consumidor nomeado (membro autenticado) e badge na navegação. Fora: realtime, anexos, push, recibo ao par.
- **DoD**: `GET /api/v1/dms/unread-count` retorna o total de mensagens do par não lidas do ator; `DmUnreadStore` alimenta badge acessível na sidebar; `/dms` atualiza o total ao carregar e ao marcar leitura; 2 contratos DB, floors `dms 17->19`/total `118->120`; e2e verifica badge na navegação; evidência/validate/release.
- **Classificação**: `IMPLEMENTACAO` (sem migration).
- **Gates remotos**: `[EV]` no head `b66a2968` — required + `e2e-browser` (9m03/8m39) verdes.
- **Rollback**: revert do merge em `dev`; sem schema/dados.

## Ciclo 153 - 2026-12-04 (naming ARIA do selo de não lidas)

**session_title:** `flora - naming ARIA do selo de não lidas (153)` · **session_id:** `orch-20261204T-153-dm-unread-aria`.

- **Decisão 80/20**: `CORRECAO` — `impacto 2 × confiança 5 × fechamento 2 × esforço⁻¹ 5 × risco⁻¹ 5 = 500/3125`. Fecha o P3 do ACR151: `aria-label` em span sem role, nome ARIA inválido para leitores de tela. Consumidor: usuário de leitor de tela.
- **DoD**: selo por conversa com `role="status"` e nome acessível válido; e2e `getByLabel('Não lidas: N')` continua passando; axe `/dms (unread badge)` limpo; somente frontend, sem dados.
- **Classificação**: `CORRECAO`.
- **Gates remotos**: `[NV]` até observação ao vivo no PR.
- **Rollback**: remover `role="status"`; sem schema/dados.

## Ciclo 154 - 2026-12-04 (realtime de mensagens diretas)

**session_title:** `flora - realtime de mensagens diretas (154)` · **session_id:** `orch-20261204T-154-dm-realtime`.

- **Decisão 80/20**: `IMPLEMENTACAO` - `impacto 5 × confiança 4 × fechamento 4 × esforço-¹ 2 × risco-¹ 4 = 640/3125`. Fecha o non-goal de realtime de DMs dos ciclos 151/152: mensagem do par aparece na conversa aberta sem reload. Consumidor: membro autenticado em `/dms`.
- **DoD**: Alice com `/dms` na conversa com Bob; Bob (segundo contexto) envia via UI; Alice recebe `NewDirectMessage` e vê a linha sem reload; assinatura valida participante/organização; canais e REST sem regressão; sem migration/dependência.
- **Classificação**: `IMPLEMENTACAO`.
- **Gates remotos**: `[NV]` até observação ao vivo no PR.
- **Rollback**: rever o merge; sem schema/dados. Clientes antigos ignoram os novos tipos.

## Ciclo 155 - 2026-12-04 (realtime de edição/exclusão)

**session_title:** `flora - realtime de edição/exclusão (155)` · **session_id:** `orch-20261204T-155-dm-realtime-edit-delete`.

- **Decisão 80/20**: `IMPLEMENTACAO` - `impacto 4 × confiança 5 × fechamento 4 × esforço-¹ 3 × risco-¹ 4 = 960/3125`. Completa create/update/delete de DMs em tempo real; consumidor: participante com conversa aberta.
- **DoD**: Bob edita -> Alice vê conteúdo/badge; Bob exclui -> Alice vê remoção/preview; REST 200/204 inalterado; canais sem regressão; sem migration.
- **Classificação**: `IMPLEMENTACAO`.
- **Gates remotos**: `[NV]` até o PR.
- **Rollback**: reverter merge; sem schema/dados.

## Ciclo 156 - 2026-12-04 (buffer de DM ao enviar durante listagem)

**session_title:** `flora - buffer de DM ao enviar durante listagem (156)` · **session_id:** `orch-20261204T-156-dm-load-buffer`.

- **Decisão 80/20**: `CORRECAO` - `impacto 2 × confiança 5 × fechamento 2 × esforço-¹ 5 × risco-¹ 5 = 500/3125`. Fecha o resíduo P3 do ACR155: envio durante fetch descartava update/delete bufferizados.
- **DoD**: `sendMessage` aplica buffers antes de invalidar o fetch; helpers puros testados; check/lint/unit/build verdes; sem backend/schema.
- **Classificação**: `CORRECAO`.
- **Gates remotos**: `[NV]` até o PR.
- **Rollback**: reverter commit; sem dados.

## Ciclo 157 - 2026-12-04 (catch-up incremental de DMs)

**session_title:** `flora - catch-up incremental de DMs (157)` · **session_id:** `orch-20261204T-157-dm-catchup`.
- **Decisão 80/20**: `IMPLEMENTACAO` - `impacto 4 × confiança 4 × fechamento 4 × esforço-¹ 3 × risco-¹ 4 = 768/3125`. Recupera mensagens perdidas por lag/reconexão sem reload.
- **DoD**: `after` retorna posteriores; open dispara fetch/merge; contrato existente cobre; sem migration.
- **Classificação**: `IMPLEMENTACAO`.
- **Gates remotos**: `[NV]` até o PR.
- **Rollback**: reverter merge; sem dados.

## Ciclo 158 - 2026-12-05 (catch-up paginado)

**session_title:** `flora - catch-up paginado (158)` · **session_id:** `orch-20261205T-158-catchup-pages`.
- **Decisão 80/20**: `CORRECAO` - `impacto 3 × confiança 5 × fechamento 3 × esforço-¹ 4 × risco-¹ 5 = 900/3125`. Fecha P3 do ACR157 (gap >100).
- **DoD**: fetch pagina até 2000; merge idempotente; unit 100+1; check/lint/build; sem backend.
- **Classificação**: `CORRECAO`.
- **Gates remotos**: `[NV]` até PR.
- **Rollback**: reverter commit; sem dados.

## Ciclo 159 - 2026-12-04 (presença em DMs)

**session_title:** `flora - presença em DMs (159)` · **session_id:** `orch-20261204T-159-dm-presence`.
- **Decisão 80/20**: `IMPLEMENTACAO` - `impacto 4 × confiança 4 × fechamento 3 × esforço-¹ 3 × risco-¹ 4 = 576/3125`. Indicador Online/Offline no header.
- **DoD**: Bob conecta -> Alice Online; fecha -> Offline; sem schema; canais/DMs unaffected.
- **Classificação**: `IMPLEMENTACAO`.
- **Gates remotos**: `[NV]` até PR.
- **Rollback**: reverter merge; sem dados.

## Ciclo 159 - 2026-12-05 (presença em DMs) — fechamento

**session_title:** `flora - presença em DMs (159)` · **session_id:** `orch-20261204T-159-dm-presence`.
- **Merge 159**: #554 `024f8ad676`; reconciliação #555 `cd2bf520c7`; dev `cd2bf520c7`, main `f81e444e83` (0.32.1).
- **Evidência**: `[EV]` local fmt/clippy/129 unit/frontend check/lint/19 unit/build; E2E 2 passed (6.8m), `20-dm-presence.png`; remoto #554 e2e 8m23/8m25 verdes; ACR159B correct.
- **Promoção 0.32.2**: PR #556 CLEAN, escalado ao SWE; merge/deploy humanos.
- **Rollback**: reverter merge; sem schema.

## Ciclo 160 - 2026-12-05 (snapshot de presença em DM)

**session_title:** `flora - snapshot presença DM (160)` · **session_id:** `orch-20261205T-160-dm-presence-snapshot`.
- **Decisão 80/20**: `IMPLEMENTACAO` - snapshot REST de presença ao abrir DM (gap do ciclo 159: sem estado inicial). `impacto 4 × confiança 4 × fechamento 4 × esforço-¹ 4 × risco-¹ 4 = 1024/3125`.
- **DoD**: abrir DM com par já online mostra Online imediatamente (snapshot); fechar socket do par mostra Offline (regressão realtime); endpoint guardado (tenant/participant); sem schema.
- **Evidência local**: `[EV]` fmt/clippy (`-D warnings`) PASS; `cargo test -p flora-api --lib realtime::tests` 4 passed; contrato DB `db_dm_presence_reports_online_peer_and_forbids_non_participant` 1 passed (postgres 127.0.0.1:5432/flora); frontend lint/check/unit(27 files,130 tests)/build PASS.
- **Promoção 0.32.2**: PR #556 merged por SWE (merge `ab92b94ed5`); reconciliação `main->dev` PR #558 merged (`c7e267dd53`).
- **Gates remotos**: `[NV]` até PR/CI.
- **Rollback**: reverter merge; sem migration.

## Ciclo 162 - 2026-12-06 (trusted proxy hops no rate limiting)

**session_title:** `flora - rate-limit trusted proxy hops (162)` · **session_id:** `orch-20261206T-162-trusted-proxy`.
- **Diagnóstico 0.a/0.b [EV]**: ALVO=flora em `github/dev@a79c62a116` (GitHub+`gh`+`check_gate_integrity.py` PASS baseline; Forgejo espelho, `fj` 410 Gone → PRs Forgejo [NV]). Drenagem vazia: `gh pr list --state open` = `[]`, 0 stashes, 1 worktree. Preservados intactos: `visual/154-157` (ledger `preserved-unmerged`), `github/chore/160-evidence-screenshot` (1 commit, sem PR/ledger → desconhecido), branch local `feature/161-dm-list-presence-dot` @dev sem spec/commits (desconhecido; por isso o ciclo é 162, não 161). CODEGRAPH sync → up to date; archify sem HTML versionado (dívida registrada, sem consumidor novo).
- **Decisão 80/20**: `CORREÇÃO` - rate limiter confia no 1º `X-Forwarded-For` e em `x-user-id` não autenticado (`rate_limit.rs:177-204`), burlável atrás do proxy do Coolify. Score: impacto 5 × confiança 5 × fechamento 4 × esforço⁻¹ 3 × risco⁻¹ 4 = **1200/3125** (C2 `/metrics` real=900; C3 anexos DM=384; C5 wildcard BF-06=600 bloqueado por operação/[NV]; C4 RLS BF-05 inelegível sem autorização SE → INBOX MDMV-Autonoma).
- **DoD**: hops=0 (default) ignora XFF rotacionado (bucket=peer); hops=1 usa o IP anexado pelo proxy ignorando entries à esquerda; refresh sem confiança em `x-user-id`. Prova: `cargo test -p flora-api rate_limit` + config + gates + CI remota GREEN no head exato. Fecha gap `ROADMAP.md:421`; env em produção permanece [NV] até o SWE setar `FLORA_APP__TRUSTED_PROXY_HOPS=1`.
- **Rollback**: reverter merge; sem migration.

## Ciclo 162 - 2026-12-06 (trusted proxy hops) — fechamento

**session_title:** `flora - rate-limit trusted proxy hops (162)` · **session_id:** `orch-20261206T-162-trusted-proxy`.
- **Merge 162**: #568 `12004271dd` (head `1ca603db73`); issues #562–#567 fechadas pelo merge.
- **Evidência**: `[EV]` local fmt/clippy (`-D warnings`)/deny/testes workspace 170 passed + direcionados (rate_limit 21, trusted_proxy_hops 4); gate-integrity + deploy-workflows PASS; remoto #568 required checks SUCCESS no head exato, `CLEAN`; ACR r1 `correct-with-findings` (C0/H2/M3/L3) e r2 sem blockers (C0/H0/M0/L2), achados corrigidos na branch — comentários no PR #568.
- **Promoção 0.32.4**: PR #569 `dev→main` CLEAN com todos os checks SUCCESS em `12004271dd`, escalado ao SWE; merge e deploy humanos. Pós-merge: setar `FLORA_APP__TRUSTED_PROXY_HOPS=1` em produção (antes [NV]) — ver INBOX `INBOX-flora-162-autorizacoes-2026-12-06.md` na MDMV-Autonoma (BF-05/RLS e BF-06/wildcard também lá, aguardando autorização/operação).
- **Preservados intactos**: `visual/154-157` (preserved-unmerged no ledger), `github/chore/160-evidence-screenshot` (sem PR/ledger → desconhecido), branch local `feature/161-dm-list-presence-dot` @dev sem spec/commits (desconhecido; por isso o ciclo foi 162).
- **Rollback**: reverter merge; sem migration.

## Reset operacional — 2026-12-06 (pós-ciclo 162)

**session_title:** `flora - reset de ambientes pós-162` · **session_id:** `orch-20261206T-162-reset`.
- **Motivo/decisão do operador**: produção nunca foi usada de fato; resetar staging **e** produção e refazer o bootstrap dos dois, com `FLORA_APP__TRUSTED_PROXY_HOPS=1` por padrão no deploy (via Coolify, não no código).
- **Execução [EV]**: bancos novos vazios criados no Coolify (`flora-staging-db-reset` `9iqgqon4jsyhjggpsicz0bpf`, `flora-prod-db-reset` `vvb5hs2ac9zttfd5oxti24qj`; antigos `flora-staging-db`/`mdmv-core` preservados para rollback); `DATABASE_URL` repontada (normal+preview) nos dois apps API; `hops=1` confirmado nos dois; redeploy forçado via API (`/deploy?force=true`) após `restart` não aplicar env nova; First Seed refeito nos dois (201; credenciais fora do repo); `check_endpoints.py ok=true` nos dois pares e login admin 200 nos dois.
- **Detalhe completo**: `docs/governance/deploy-coolify-cloudflare.md` §11. Rollback: repontar `DATABASE_URL` para os serviços antigos e redeployar.

## Ciclo 163 - 2026-12-06 (métricas reais no /metrics)

**session_title:** `flora - métricas reais no /metrics (163)` · **session_id:** `orch-20261206T-163-metrics`.
- **Diagnóstico 0.a/0.b [EV]**: ALVO=flora em `github/dev@2a2cafd7f5`; drenagem vazia (0 PRs abertos, 0 stashes, 1 worktree); preservados intactos `visual/154-157` (ledger `preserved-unmerged`), `github/chore/160-evidence-screenshot` (desconhecido), `feature/161-dm-list-presence-dot` vazia em `a79c62a` (desconhecido — por isso o ciclo é 163). Gate baseline PASS; codegraph up to date; archify sem HTML versionado (sem finalize: sem consumidor novo). Topologia: `main@ae039a` fora de `dev` pós-promoção — reconciliação `main→dev` provisionada no fechamento (padrão 155–160).
- **Decisão 80/20**: `IMPLEMENTAÇÃO` - `/metrics` estático (`health.rs:100-124`) não mede nada; gap em `ROADMAP.md:424`/`OBJETIVO.md:467`, com tensão ADR-0001 (mecanismo "static") vs research 035 (upgrade mínimo honesto p/ host único). Score: impacto 3 × confiança 5 × fechamento 3 × esforço⁻¹ 3 × risco⁻¹ 4 = **540/3125**. Alternativa CORREÇÃO flake WCAG e2e `/dms` (audit sem `settleAnimations()` na transição de 150ms; falso-vermelho advisory 47620702153 vs passe 47620742207 no mesmo head) = 450 — próximo candidato nomeado, escopo separado.
- **DoD**: `curl /metrics` após tráfego mostra contadores reais (método×classe, histograma, pool, uptime) mantendo as linhas legadas; prova por `cargo test -p flora-api metrics` + health + gates + CI GREEN no head exato. Fecha o gap de observabilidade do ROADMAP (OTLP segue diferido). Venue (0.8): gates focados locais; CI remota GitHub como prova.
- **Rollback**: reverter merge; sem migration.

## Ciclo 163 - 2026-12-06 (métricas reais no /metrics) — fechamento

**session_title:** `flora - métricas reais no /metrics (163)` · **session_id:** `orch-20261206T-163-metrics`.
- **Merge 163**: #578 `59658b4b9` (head `6a6e60cab`); issues #572–#577 fechadas pelo merge. Reconciliação `main→dev` #579 `3f1a8f7f1` (árvore idêntica à de `dev` pré-merge) antes da promoção.
- **Evidência**: `[EV]` local fmt/clippy (`-D warnings`)/deny/testes workspace 176 passed; remoto #578 required checks SUCCESS no head exato + CLEAN; ACR r1 `incorrect` (C-1 exposition colada) corrigida, r2 `CORRECT` C0/H0/M0/L0 — comentários no PR #578. Achado só-saiu-no-remoto: handler de teste que só compilava no toolchain local (fix tipado, sem código de produção).
- **Promoção 0.32.5**: PR #580 `dev→main` escalado ao SWE (merge/deploy humanos). Env `FLORA_APP__TRUSTED_PROXY_HOPS=1` já presente nos dois apps API do Coolify (reset de 2026-12-06); cadeia Cloudflare+Traefik pode ter 2 hops — validar pelos logs de sessão.
- **Próximo candidato nomeado**: CORREÇÃO do flake WCAG no e2e do `/dms` — audit em `seed-flow.e2e.ts:480` sem `settleAnimations()` amostra a transição de 150ms disabled→enabled (~1.3:1 no meio; endpoints 5.87:1); falso-vermelho advisory demonstrado (run 47620702153 falha vs 47620742207 passe, mesmo head). Fix mínimo: `settleAnimations` no helper `auditAccessibility`.
- **Preservados intactos**: `visual/154-157` (preserved-unmerged), `chore/160-evidence-screenshot` (desconhecido), `feature/161-dm-list-presence-dot` vazia (desconhecido).
- **Rollback**: reverter merge; sem migration.

## Ciclo 164 - 2026-12-06 (correção do flake WCAG no e2e do /dms)

**session_title:** `flora - correção flake WCAG e2e /dms (164)` · **session_id:** `orch-20261206T-164-wcag`.
- **Diagnóstico 0.a/0.b [EV]**: drenagem vazia (0 PRs abertos; #580 mergeado pelo SWE às 13:36Z, merge `c8008b500`), checkout limpo em `dev@43c4766ba`, preservados intactos (`visual/154-157`, `chore/160-evidence-screenshot`, `feature/161` vazia). Gate baseline PASS; codegraph up to date.
- **Decisão 80/20**: `CORREÇÃO` - o audit axe em `seed-flow.e2e.ts:480` roda sem `settleAnimations()` dentro da transição de 150ms disabled→enabled do botão de submit do composer (contraste cruza ~1.3:1 no meio; endpoints 5.87:1/5.58:1 passam). Falso-vermelho advisory demonstrado: run 47620702153 (push) falhou `color-contrast` no mesmo head em que 47620742207 (PR) passou. Score: impacto 3 × confiança 5 × fechamento 2 × esforço⁻¹ 4 × risco⁻¹ 5 = **600/3125** (acima de anexos em DM ~216; BF-05/BF-06 inelegíveis por autorização). Classe GOVERNANÇA-de-teste elegível por falso-vermelho demonstrável (0.9), teto respeitado (162 CORREÇÃO de segurança, 163 IMPLEMENTAÇÃO).
- **DoD**: `auditAccessibility` estabiliza animações antes de toda varredura + porta da API do e2e via `E2E_API_ORIGIN` (default inalterado); prova: seed-flow local verde na porta alternativa (3100) + e2e-browser remoto SUCCESS nos dois eventos do PR. Fecha o falso-vermelho recorrente do job advisory.
- **Rollback**: reverter merge (só código de teste).

## Ciclo 164 - 2026-12-06 (correção do flake WCAG e2e /dms) — fechamento

**session_title:** `flora - correção flake WCAG e2e /dms (164)` · **session_id:** `orch-20261206T-164-wcag`.
- **Merge 164**: #587 `5750b3541` (head `de414353b`); issues #582–#586 fechadas pelo merge. Reconciliação `main→dev` #588 `4e45486db` (árvore idêntica) antes da promoção.
- **Evidência**: `[EV]` local check/lint/unit-server verdes + seed-flow completo PASS na porta alternativa 3100 (23/23 audits sem achados, incl. `/dms (conversation selected)`; adaptações de infraestrutura registradas no `evidence.md`); remoto #587 required+e2e SUCCESS nos dois eventos no head exato; ACR `correct-with-findings` C0/H0/M1/L3 (M-1 documental corrigido pré-merge) — comentário no PR #587.
- **Promoção 0.32.6**: PR #589 `dev→main` CLEAN/verde no head final, escalado ao SWE (merge/deploy humanos).
- **Preservados intactos**: `visual/154-157` (preserved-unmerged), `chore/160-evidence-screenshot` (desconhecido), `feature/161-dm-list-presence-dot` vazia (desconhecido), untracked `.specify/memory/INBOX-modern-web-guidance-2026-12-06.md` de outra sessão (não tocado).
- **Rollback**: reverter merge; só código de teste.

## Ciclo 165 - 2026-12-06 (modern web guidance via INBOX)

**session_title:** `flora - modern web guidance via INBOX (165)` · **session_id:** `orch-20261206T-165-mwg`.
- **Herança**: delegação `INBOX-modern-web-guidance-2026-12-06.md` da sessão de assess do HQ (decisão `go`/`ADAPT`); classificada herdável e registrada no ledger com `inherited_from`. Drenagem: único PR aberto é a promoção #589 do ciclo anterior (GREEN, aguardando SWE — registrado, não drenado). Três sessões `impl/*` ativas em worktrees próprias (paths sujos mapeados) — escopo desenhado sem colisão (alvo em `apps/frontend/AGENTS.md` novo, não no raiz sujo; sem tocar `rust.yml`).
- **Decisão 80/20**: `IMPLEMENTAÇÃO` (config/política + correção `color-scheme`) - score: impacto 3 × confiança 4 × fechamento 3 × esforço⁻¹ 3 × risco⁻¹ 4 = **432/3125** (anexos em DM ~216; BF-05/BF-06 inelegíveis por autorização). Herança precede feature nova (0.0/0.1).
- **DoD**: skill pinada com lockfile commitado; telemetria off documentada/aplicada; `engines`+`browserslist`+alvo e PM documentados; `color-scheme` meta+CSS coerente com o tema; scan pinado triado; gates + seed-flow verdes. Fecha os 5 critérios de aceite do INBOX.
- **Rollback**: reverter merge (skill/lockfile removíveis sem efeito em runtime).

## Ciclo 165 - 2026-12-06 (modern web guidance via INBOX) — fechamento

**session_title:** `flora - modern web guidance via INBOX (165)` · **session_id:** `orch-20261206T-165-mwg`.
- **Merge 165**: #596 `345b12b32` (head `837cb7d3c`); issues #591–#595 fechadas pelo merge. Reconciliação `main→dev` #597 `7f5c53db2` (árvore idêntica). Herança registrada com `inherited_from` da sessão de assess MWG do HQ.
- **Evidência**: `[EV]` gates frontend verdes (check 0/0, lint, 130 unit, build), scan pinado 1.0.3 exit 0 (1 falso positivo triado pela rubrica `dropWhen`), seed-flow local verde (5.1m, 23/23 audits), ACR C0/H0/M2/L3 (M1 corrigida pré-merge, M2 disposicionada) — comentário no PR #596.
- **Promoção 0.32.7**: PR #598 `dev→main` CLEAN/verde, escalado ao SWE (merge/deploy humanos).
- **Incidente registrado**: remoção de 2 linhas de `_sqlx_migrations` no DB de dev `flora` (migrations órfãs de worktree desaparecida), feita para destravar a prova local sem confirmação prévia — INBOX `INBOX-flora-mwg-db-mutation-2026-12-06.md` na MDMV-Autonoma.
- **Preservados intactos**: `visual/154-157` (preserved-unmerged), `chore/160-evidence-screenshot` (desconhecido), `feature/161` vazia (desconhecido), untracked `INBOX-modern-web-guidance-2026-12-06.md` de outra sessão (não tocado).
- **Rollback**: reverter merge (skill/lockfile removíveis).

## Ciclo 167 - 2026-12-06 (resync de presença em DM)

**session_title:** `flora - resync de presença em DM (167)` · **session_id:** `orch-20261206T-167-presence`.
- **Drenagem [EV]**: 0 PRs abertos para dev; promoção #598 mergeada pelo SWE (main d0203781c, deploy API ok, **web falhou por timeout do webhook Coolify** → INBOX MDMV-Autonoma). Reconciliação fast-forward #600 mergeada (dev fb5723caf; main ancestral).
- **Herança [EV]**: 3 worktrees `impl/*` com commits locais preservadas por decisão do operador (sem PR/ledger); `INBOX-modern-web-guidance` untracked de outra sessão preservado; `visual/154-157`, `chore/160-evidence-screenshot`, `feature/161` vazia preservados.
- **Decisão 80/20**: `CORREÇÃO` - presença stale após reconnect do WS (evento best-effort sem replay; sem resync REST fora de select/refresh). Score: impacto 3 × confiança 4 × fechamento 2 × esforço⁻¹ 5 × risco⁻¹ 5 = **600/3125**.
- **DoD**: `onDmCatchup` ressincroniza presença via REST; prova: gates frontend + seed-flow local PASS + e2e remoto SUCCESS nos dois eventos. Rollback: reverter merge (1 linha).

## Ciclo 167 - 2026-12-06 (resync de presença em DM) — fechamento

**session_title:** `flora - resync de presença em DM (167)` · **session_id:** `orch-20261206T-167-presence`.
- **Merge 167**: #604 `b22629ee9` (head `615c12d99`); issues #601–#603 fechadas. Reconciliação fast-forward #600 `fb5723caf` (main d0203781c ancestral; ACR CORRECT).
- **Evidência**: `[EV]` local check 0/0, lint 0, 130 unit; remoto #604 required SUCCESS + `e2e-browser` SUCCESS nos dois eventos no head exato; ACR r1 sem blockers (M2 corrida snapshot×evento corrigida por guarda monotônica, L1/L2 corrigidos), r2 APPROVE C0/H0/M1(diferido)/L0. S2 local BLOCKED: DB compartilhado contém migrations de sessões impl/* ativas — não mutado (INBOX anterior na MDMV-Autonoma).
- **Promoção 0.32.8**: PR #605 `dev→main` escalado ao SWE. Pendências do SWE: reexecutar deploy web de produção (falhou na 0.32.7 por timeout do webhook; INBOX `INBOX-flora-deploy-web-producao-falhou-2026-12-06.md`), validar `/metrics` vivo (verificado: contadores reais em produção), decidir BF-05/BF-06 e o follow-up do e2e determinístico de reconexão.
- **Preservados intactos**: `visual/154-157`, `chore/160-evidence-screenshot`, `feature/161` vazia, `INBOX-modern-web-guidance` untracked de outra sessão, 3 worktrees `impl/*` (decisão do operador: preservar).
- **Rollback**: reverter merge.

## Ciclo 168 — e2e determinístico de presença em DM (2026-12-07)

- **session_title**: `flora - e2e determinístico de presença em DM (168)` · **session_id**: `orch-20261207T-168-presence-e2e` · branch `feature/168-dm-presence-e2e` sobre `github/dev@e65452566`.
- **Decisão 80/20**: `CORREÇÃO` · score 3×4×3×½×½ = **9/3125** (denominador 3125). Critério: flake de teste com consumidor real (CI advisory `e2e-browser`, devs); candidatos Tier 4 (release/RLS/bootstrap) inelegíveis sem autorização.
- **DoD**: `seed-flow.e2e.ts` aguarda o catchup do WS (GET `/dms/{id}/messages` com `after=`) antes de fechar o contexto do par; a asserção ao vivo `Offline` não perde mais o evento por socket ainda não aberto. Prova: gates frontend + seed-flow em PG18 descartável + `e2e-browser` remoto nos dois eventos.
- **Evidência**: `[EV]` causa raiz em `websocket.rs:900` (leave→publish) e `forward_hub_event` (Org→PresenceChanged), hub sem replay; 1ª execução local falhou por ambiente (`webServer` 120s durante compilação), API pré-compilada e repetida. `[NV]` CI remota.
- **Rollback**: reverter merge (um arquivo de teste).

### Correção append-only e fechamento do 168 (2026-12-07)

- A nota acima descreve a **1ª versão** do sinal de espera (resposta HTTP de catchup com `after=`). Ela foi **rejeitada** pela CI remota (`e2e-browser` FAIL nos dois eventos do PR #614) e pela ACR (H1: o catchup não dispara em carga inicial) e substituída pela espera do frame WS `DmSubscribed`, que prova socket aberto e inscrição no hub antes de derrubar o socket do par.
- **Evidência final**: `[EV]` `seed-flow.e2e.ts` PASS em 2 execuções locais consecutivas em PG18 descartável (23 auditorias WCAG sem achados, 35 capturas); `[EV]` remoto no head `6afcc62`: required SUCCESS e `e2e-browser` SUCCESS nos dois eventos. ACR rodada 2: CORRECT C0/H0/M0 (L1/L2 advisory).
- **Merge**: PR #614 (`d606163b7`) em `dev`.
- **Promoção 0.32.9**: PR #615 `dev→main` (head `d606163b7`, required+e2e GREEN, CLEAN) escalado ao SWE. Nenhum agente mescla `main` nem executa deploy.
- **Rollback**: reverter merge.

## Ciclo 169 — anexos em DM (2026-12-07)

- **session_title**: `flora - anexos em DM (169)` · **session_id**: `orch-20261207T-169-dm-attachments` · branch `feature/169-dm-attachments` sobre `github/dev@12b83b67c`.
- **Decisão 80/20**: `IMPLEMENTAÇÃO` · score 5×3×4×¼×¼ = **3.75/3125**. Fecha o último gap implementável explícito do Seed em DMs; candidatos Tier 4 seguem inelegíveis.
- **DoD**: anexo por mensagem (upload do autor, metadados na listagem, download pelos participantes, substituição e limpeza no delete), provado por 2 contratos DB novos + gate 123.
- **Evidência `[EV]`**: fmt/clippy/workspace 180 passed; dms 22/22 em PG18; gate PASS 12 legs/123; frontend 0/0, lint 0, 132 unit. `[NV]` e2e remoto.
- **Rollback**: reverter merge; migração aditiva sem uso.

## Ciclo 170 — notificação in-app de nova DM (2026-12-07)

- **session_title**: `flora - notificação in-app de nova DM (170)` · **session_id**: `orch-20261207T-170-dm-notifications` · branch `feature/170-dm-notifications` sobre `github/dev@2c6acccbc`.
- **Decisão 80/20**: `IMPLEMENTAÇÃO` · score 4×4×2×⅓×½ = **5.33/3125**. Lacuna verificada: DMs não notificavam o par (canais notificam replies).
- **DoD**: DM recebida gera uma não lida `DirectMessage` por conversa, com `/dms`; autor não recebe; contrato DB + gates provam.
- **Evidência `[EV]`**: fmt/clippy/workspace 180 passed; dms 23/23 em PG18; gate PASS 12 legs/124; frontend 0/0, lint 0, 132 unit. `[NV]` e2e remoto.
- **Rollback**: reverter merge.

## Ciclo 171 — import/export CSV de tarefas (2026-12-07)

- **session_title**: `flora - import/export CSV de tarefas (171)` · **session_id**: `orch-20261207T-171-tasks-io` · branch `feature/171-tasks-import-export` sobre `github/dev@ad2d97dac`.
- **Decisão 80/20**: `IMPLEMENTAÇÃO` · score 4×3×3×¼×⅓ = **3.0/3125**. Fecha o item P1 "import/export" do OBJETIVO.
- **DoD**: exportar tarefas de um workspace em CSV e reimportar criando tarefas válidas com inválidas reportadas; provado por 2 contratos DB + gates.
- **Evidência `[EV]`**: fmt/clippy/workspace 185 passed; tasks 11/11 em PG18; gate PASS 12 legs/126; frontend 0/0, lint 0, 132 unit. `[NV]` e2e remoto.
- **Rollback**: reverter merge.

## Ciclo 172 — notas markdown leves (2026-12-07)

- **session_title**: `flora - notas markdown leves (172)` · **session_id**: `orch-20261207T-172-notes` · branch `feature/172-notes` sobre `github/dev@b753f5f67`.
- **Decisão 80/20**: `IMPLEMENTAÇÃO` · score 4×3×3×¼×⅓ = **3.0/3125**. Primeira fatia da Fase 7, item P1 do OBJETIVO.
- **DoD**: membro cria/lista/lê/edita/exclui nota do seu workspace; outra org não vê; UI com editor + preview escapado. Prova: 2 contratos DB, gates e unit do renderer.
- **Evidência `[EV]`**: fmt/clippy/workspace 185 passed; notes 2/2 em PG18; gate PASS 13 legs/128; frontend 0/0, lint 0, 134 unit. `[NV]` e2e remoto.
- **Rollback**: reverter merge; tabela `notes` pode permanecer sem uso.

## Ciclo 173 — round-trip do CSV de tarefas (2026-12-07)

- **session_title**: `flora - round-trip do CSV de tarefas (173)` · **session_id**: `orch-20261207T-173-csv-roundtrip` · branch `feature/173-csv-roundtrip` sobre `github/dev@c7562b904`.
- **Decisão 80/20**: `CORREÇÃO` · score 3×5×2×1×1 = **30/3125**. Bug de dados do #643 L2: o import gravava o `'` de neutralização.
- **DoD**: `restore_formula(neutralize_formula(v)) == v` para `= + - @`, `'texto` preservado, e contrato de import cria `=SUM(A1)` de `'=SUM(A1)`. Prova: unit + contrato + gates.
- **Evidência `[EV]`**: fmt/clippy 0; workspace 187 passed/129 ignored; contrato de import 1/1 em PG18; gate PASS 128 (sem mudança de piso). `[NV]` e2e remoto.
- **Rollback**: reverter merge.

## Ciclo 174 — busca de notas (2026-12-07)

- **session_title**: `flora - busca de notas (174)` · **session_id**: `orch-20261207T-174-notes-search` · branch `feature/174-notes-search` sobre `github/dev@0723941be`.
- **Decisão 80/20**: `IMPLEMENTAÇÃO` · score 3×4×2×½×½ = **6.0/3125**. Integra o módulo de notas recém-entregue ao consumidor de busca.
- **DoD**: nota do workspace aparece em `/api/v1/search?q=` como `note` para a org dona, some após delete e não vaza para outra org. Prova: contrato DB + gates.
- **Evidência `[EV]`**: fmt/clippy 0; workspace 187 passed/0 failed; search 9/9 em PG18; gate PASS 129; frontend 0/0, lint 0, 134 unit. `[NV]` e2e remoto.
- **Rollback**: reverter merge.

## Ciclo 175 — repaginação do CI/CD, Fase A (2026-12-08)

- **session_title**: `flora - repaginação do CI/CD fase A (175)` · **session_id**: `orch-20261208T-175-ci` · branch `feature/175-ci-cd-repaginacao` sobre `github/dev@7e24d378b`.
- **Decisão 80/20**: `GOVERNANÇA`/`IMPLEMENTAÇÃO` de infraestrutura · assessment `ci-cd-repaginacao` com Veredito go/ADAPT · Fase A sem mudar required checks.
- **DoD**: feature branch valida uma vez (PR), concorrência cancela só PR, cache Rust/Bun ativo, Postgres descartável em tmpfs, mesmos 4 required e 129 contratos.
- **Evidência `[EV]`**: YAML parse OK; gate PASS (129); deploy contract + self-test PASS. `[NV]` ganho de duração e validação ao vivo até o PR rodar.
- **Rollback**: reverter merge.

## Ciclo 176 — CI Fase B1: gating de jobs advisory (2026-12-08)

- **session_title**: `flora - CI fase B1, gating de jobs advisory (176)` · **session_id**: `orch-20261208T-176-ci-b1` · branch `feature/176-ci-advisory-gating` sobre `github/dev@35b0d3f3b`.
- **Decisão 80/20**: `GOVERNANÇA`/infraestrutura · Fase B1 do assessment `ci-cd-repaginacao` · score 3×4×2×½×1 = **12/3125**.
- **DoD**: `changes` decide `ui`/`deps`; e2e só com `ui` (cache + frozen lockfile); vet só com `deps`; 4 required intactos e PR verde.
- **Evidência `[EV]`**: YAML OK; gate PASS 129; deploy contract + self-test PASS. `[NV]` skip em docs-only e execução ao vivo até o PR.
- **Rollback**: reverter merge.

## Estado verificado — 2026-12-08 (ciclo 177 — permissões finas; em curso)

- `[EV]` Reconciliação pós-#686: PR #687 merged (dev `dceaa4663`); `main` é ancestral de `dev`.
- `[EV]` Ciclo 177 (`feature/177-fine-grained-permissions`): enforcement das permissões declaradas do papel nas mutações de tarefas (create/update/import `task:write`, delete `task:delete|admin`) e notas (create/update `workspace:write|admin`, delete admin), via helper `ensure_any_permission_in_tx` em `tenant.rs`; leituras inalteradas. Contratos novos `db_viewer_cannot_write_or_delete_tasks` / `_notes` provam 403 para Viewer e sucesso para Owner; fixtures Owner pré-existentes ganham wildcard `*` (semântica de bootstrap). Locais PG18 (`flora177` descartável): notes 3/3, tasks 12/12, notifications 6/6 (fixture Member corrigida pós-ACR C1/CI RED inicial), fmt/clippy PASS, `check_gate_integrity.py` PASS (13 legs/131 contratos; tasks 11->12, notes 2->3). Evidência: `.specify/validations/177-fine-grained-permissions/evidence.md`.
- `[NV]` CI remoto no head do PR, ACR independente, promoção `dev -> main` do ciclo e deploy/produção.
- Limitação registrada: UI não oculta botões para Viewer (403 via `apiErrorMessage` existente); `task:assign` e enforcement em channels/files/messages ficam para ciclos seguintes.

## Estado verificado — 2026-12-08 (ciclo 178 — task:assign; em curso)

- `[EV]` Drenagem: PRs #689-#692 (sessão paralela ativa, heartbeat 15:30Z) GREEN porém BEHIND e de dono ativo — preservados intocados, não herdados; #693 segue aguardando o SWE.
- `[EV]` Ciclo 178 (`feature/178-task-assign`): enforcement de `task:assign|workspace:admin|org:admin` nas transições de atribuição de tarefas (create com outro responsável; PATCH que troca o responsável não-nulo) — self-assign e unassign permanecem no nível de escrita. Papel Member ganha `task:assign`/`TaskAssign` nos dois sites de criação (`org.rs`, `dev-seed.sql`); fixture Member de `notifications` ganha `task:assign`. Contratos PG18 em DB descartável `flora178`: tasks 13/13 (novo `db_task_assign_requires_permission`), notes 3/3, notifications 6/6; fmt/clippy PASS; `check_gate_integrity.py` PASS (13 legs/132; tasks 12->13). Evidência: `.specify/validations/178-task-assign/evidence.md`.
- `[NV]` CI remoto no head do PR, ACR independente, promoção `dev -> main` do ciclo e deploy/produção.
- Limitação registrada: UI ainda não é permission-aware (follow-up: expor permissões ao frontend); enforcement em channels/files/messages segue como follow-up.


## Estado verificado — 2026-12-08 (ciclo 178 — fechamento; append-only)

- `[EV]` ACR r1 do #697: CORRECT (C0/H0/M1/L2). M1 endereçado com migração de dados `20261208000001_member_task_assign.sql` (backfill de `task:assign`/`TaskAssign` em papéis Member builtin já persistidos; provada em `flora180`: UPDATE 1 e idempotente no 2º run). Branch atualizada com `dev` pós-#689/#698 (merge limpo `dc1f5d405`); contratos tasks 13/13, notifications 6/6, notes 3/3 em PG18 descartável; oracle 132 PASS. Evidência: `.specify/validations/178-task-assign/evidence.md`.
- `[EV]` Reconciliação 179 herdada e mergeada via #698 (`dev@ab9d48faf`; `main` ancestral de `dev` exit 0); sessão paralela anterior concluída (#689 mergeado, canários fechados) — nenhum path alheio tocado além da herança formal registrada no ledger.
- `[NV]` CI remoto no head final do #697, ACR r2 incremental, promoção `dev -> main` do ciclo e deploy/produção.

## Estado verificado — 2026-12-08 (ciclo 181 — canais/arquivos; em curso)

- `[EV]` Drenagem: #699 mergeado pelo SWE (17:56Z); PR #701 (reconciliação pós-#699) GREEN/CLEAN com dono ativo (ACR 18:46Z) — preservado intocado; mergeou durante o ciclo e esta branch fez fast-forward para `dev@afc2caed7`.
- `[EV]` Ciclo 181 (`feature/181-channel-file-permissions`): enforcement das permissões declaradas nas mutações de canais/mensagens (create `channel:write`; post `message:write|channel:write`; edit `message:edit|message:write` com autoria mantida; delete `message:delete` com bypass admin) e arquivos (upload `file:write`; delete dono-ou-`file:delete|admin`). Seed Member já detém as permissões (sem migração). Contratos PG18 em DB descartável `flora181`: messaging 12/12 (novo `db_viewer_cannot_write_channels_or_messages`), files 9/9 (novo `db_viewer_cannot_upload_and_admin_deletes_file`), notifications 6/6 (fixture +`message:write`), regressões search/websocket/dms/tasks/notes verdes; fmt/clippy/oracle (13 legs/134) PASS. Evidência: `.specify/validations/181-channel-file-permissions/evidence.md`.
- `[NV]` CI remoto no head do PR, ACR independente, promoção `dev -> main` do ciclo e deploy/produção.
- Limitações registradas: caminho WebSocket de postagem sem o guard HTTP (follow-up nomeado); UI não permission-aware; leituras seguem por membership (decisão 177).

- `[EV]` ACR r1 do #702: CORRECT com M1 residual (postagem WebSocket sem guard) + 4 lows — todos endereçados na mesma entrega: guard `message:write` no caminho WS com contrato de socket real (`db_ws_send_message_requires_write_permission`, viewer recebe frame FORBIDDEN e nada persiste; writer recebe `MessageSent`), guard de escrita no preflight de upload (antes de estágio), remapeamento só de `Forbidden` nas deleções, e gaps de contrato fechados (viewer delete, autor sem edit, upload metadata). Suítes finais em `flora181`: websocket 10/10, messaging 12/12, files 9/9, notifications 6/6, dms/search/tasks/notes verdes; oracle 135 PASS; clippy/fmt/deny PASS (lockfile +2 linhas — mesma versão já resolvida).

## Estado verificado — 2026-12-08 (ciclo 182 — gate-proof wait; em curso)

- `[EV]` Causa raiz viva (run 48148900448): `proof poll: 1 attempt(s), deadline 600s` — o wait engajava (GH_TOKEN ok), mas `is_pending()` não classificava `status='in_progress'` como pendente, então o poll saía na 1ª tentativa enquanto rust-build/db-tests rodavam (proofs aterrissaram 20:03-20:05Z). Deploys de dev vermelhos desde o #700 (18:37/18:51/20:01Z).
- `[EV]` Ciclo 182 (`fix/182-gateproof-wait-window`): `is_pending` cobre indecisos com fail-fast em falha completa; deadline 1800s pinado na linha canônica dos 4 workflows; `workflow_dispatch` espera; token via GITHUB_TOKEN/GH_TOKEN/GH_ENTERPRISE_TOKEN. Regressão fiel à forma viva no self-test. Locais: gate-proof self-test PASS, deploy-workflows + self-test PASS (mutação `wait pin removed`), integrity 135 PASS, path-policy PASS. Evidência: `.specify/validations/182-gateproof-wait-window/evidence.md`.
- `[NV]` CI remoto no head do PR, ACR independente, prova viva pós-merge (push em dev) e promoção `dev -> main`.

- `[EV]` Prova viva parcial (run 48155718036, 20:38Z): o poll agora espera de verdade (4 tentativas, deadline 1800s), mas revelou o 2º defeito — o cross-check de run-id comparava o proof só com o run mais recente (PR-merge `48155732581`), rejeitando o proof válido do run de push (`48155717998`). Correção 182b na mesma branch: aceitar o run id de qualquer run completed/success do job no SHA (regressão no self-test). [NV] prova viva final aguarda merge.

- `[EV]` Prova viva FINAL (2026-12-09T00:57Z): push run `48199829200` em `dev@5ccc989d6` (pós-#705) — `gate-proof: PASS` após `proof poll: 11 attempt(s), deadline 1800s`; login GHCR, build e webhook executaram; run `completed/success`. Deploys de dev voltam a funcionar com o verificador esperando os proofs. ACR do #705 CORRECT (C0/H0/M0/L3; L1 endereçado com fixture de run falho). Promoção #703 segue aguardando o SWE — agora com o caminho de deploy destravado nos dois lados (dev provado; main usa o mesmo verificador).

- `[EV]` Irmão web no mesmo push (`48199829221`, 00:57:14Z) falhou por corrida residual do snapshot: proof recém-publicado cujo run ainda lia `in_progress` enquanto o run PR-merge já completara — mismatch não-pendente encerrou o poll 2s antes do run da API passar. Correção 182c: mismatch transitório (`not yet decidable`) é pendente; mismatch estável continua fail-fast. [NV] prova viva aguarda merge.

- `[EV]` Prova viva 182c (2026-12-09T01:29Z): runs de push `48204653000` (api) e `48204652971` (web) em `dev@c56a309e1` — ambos `gate-proof: PASS` (10 tentativas) e `completed/success`; o web, que falhou no snapshot transitório às 00:57Z, deploya limpo. ACR do #707 CORRECT (C0/H0/M0/L3; L2 endurecido no head final). Ciclo 182 fechado; promoção #703 segue com o SWE (caminho de deploy destravado em dev; em `main` o mesmo verificador vale).

## Estado verificado — 2026-12-09 (ciclo 183 — permissões na UI; em curso)

- `[EV]` Drenagem: zero PRs para `dev`; #703 CLEAN/GREEN aguardando o SWE (reconfirmado) — preservado intocado.
- `[EV]` Ciclo 183 (`feature/183-my-permissions`): `GET /api/v1/roles/me` com canonicalização (`*`→27 canônicas, legado→canônico, desconhecido descartado) e guarda membership-only; frontend com `PermissionStore`/`hasPermission` e affordances de escrita ocultas sem permissão (tarefas, notas, canais/composer, arquivos). Contratos PG18 em DB descartável `flora183`: rbac 7/7; fmt/clippy/oracle (13 legs/136) PASS; frontend check/lint/Vitest server 142/build PASS. Evidência: `.specify/validations/183-my-permissions/evidence.md`.
- `[NV]` CI remoto no head do PR, ACR independente, promoção `dev -> main` do ciclo, E2E visual completo e deploy/produção.
- Limitação registrada: gating é UX (servidor segue autoritativo); a lista de permissões duplicada WS/HTTP (L4 do 181) permanece follow-up.

- `[EV]` ACR r1 do #709 INCORRECT (H1 composer de thread sem gate; M: select de status visível, fallbacks admin ausentes, delete de arquivo próprio do Member seed) — tudo endereçado na mesma entrega: ThreadReply com `canSend`, status/drag condicionais no KanbanBoard, listas any-of completas (com admins) nas 5 superfícies, `owner_id` no DTO de anexo + regra dono-ou-delete por arquivo, contrato com igualdade de conjunto (27) e tentativa cross-org genuína (401 no extrator). Suítes re-verdes (rbac 7/7, frontend 142). Job advisory `e2e-browser` vermelho no head (`Carol Viewer` heading em /dms — superfície não tocada pelo diff): rerun como diagnóstico; required não afetados.

- `[EV]` Fechamento 183: #709 mergeado (`dev@0ca4ef488`) após ACR r2 CORRECT e `e2e-browser` advisory verde no head final (o vermelho inicial era bucket de rate-limit 100/60s estourado pelo request extra de layout — corrigido com cache por identidade no store + dreno de 61s antes dos passos DM no seed-flow). Runs de push em dev verdes (api/web). Promoção #703 segue com o SWE.

## Estado verificado — 2026-12-09 (ciclo 184 — permissões em DMs; em curso)

- `[EV]` Lights-out recusado no preflight (sem supervisor nomeado p/ este agente, disco 87%, kill-switch não ensaiado, sem deny-config do harness) — registrado no ledger; operação seguirá atendida.
- `[EV]` Ciclo 184 (`feature/184-dm-permissions`): enforcement das listas do 181 nas mutações de DM (post/edit/delete/attach; autoria mantida; sem bypass de moderação p/ o peer) + gating da página de DMs espelhando as listas. Contratos PG18 em DB descartável `flora184`: dms 24/24 (novo `db_viewer_participant_cannot_write_dms`), regressões notifications/search/websocket/tasks/notes verdes; fmt/clippy/oracle (13 legs/137) PASS; frontend check/lint/Vitest 142/build PASS. Evidência: `.specify/validations/184-dm-permissions/evidence.md`.
- `[NV]` CI remoto no head do PR, ACR independente, promoção do ciclo e deploy/produção.

- `[EV]` ACR r1 do #713 INCORRECT (H1: step de delete ao vivo do Bob seedado quebra — Member sem `message:delete`; M1: negações author-side de edit/attach não provadas) — corrigidos na mesma entrega: seed-flow afirma ausência do affordance p/ Bob (cobertura de delete segue via Alice), contrato com mensagem SQL-seeded do Viewer (edit/attach 403 como autor) + sucesso do admin-autor, guards em nível de função no frontend. Backend já estava correto na r1.

## Estado verificado — 2026-12-09 (ciclo 185 — gestão de canais; em curso)

- `[EV]` Decisão 80/20 (v5 §F, denominador 3125): candidato `channel:rename/delete` — impacto 4 × confiança 5 × fechamento 3 × esforço⁻¹ 4 × risco⁻¹ 4 = **960**. Filtro de consumidor: adms/membros gerindo canais na UI; fecha o item "permissões finas" (superfície final sem enforcement: `channel:delete` existe no enum/seed/UI mas nenhum handler o consulta). DoD: PATCH/DELETE /channels/{id} com guards espelhando 181, métodos _in_tx org-scoped, contrato novo (messaging 12->13, total 138), UI gated; prova = contratos PG18 + required verdes no PR. Alternativas descartadas: digest/email (sem consumidor/config de envio — esforço/risco altos), soft-delete de canal (schema é cascade físico; follow-up nomeado).
- `[NV]` CI remoto, ACR, promoção e deploy.
- `[EV]` Execução 185: rotas + repo _in_tx + contrato (messaging 13/13) + UI gated; suítes completas verdes em PG18 descartável `flora185`.
- `[EV]` ACR r1 do #716 INCORRECT (H1: confirmação de delete/draft vazavam entre canais; M1: delete relendo seleção pós-await) — corrigidos na mesma entrega ($effect de reset + target capturado; contrato +oversize/missing). Backend/repo/pisos já estavam corretos na r1.

## Estado verificado — 2026-12-09 (ciclo 186 — fonte única de permissões; em curso)

- Decisão 80/20 (v5 §F/3125): `policy` canônica — impacto 3 × confiança 5 × fechamento 2 × esforço⁻¹ 4 × risco⁻¹ 5 = **600**. Consumidor: toda rota de mutação (drift entre cópias é o risco nomeado em 3 ACRs). DoD: definição única por lista em flora-core, suíte DB completa verde sem mudar expectativas, board sem select de responsável para quem não tem task:assign.
- `[EV]` Execução 186: listas centralizadas em `flora-core` (grep = definição única), suíte DB completa **138/138 verde sem mudar expectativas**, board gated por task:assign; clippy workspace 0.

## Estado verificado — 2026-12-09 (ciclo 187 — soft-delete de canais; em curso)

- Decisão 80/20 (v5 §F/3125): soft-delete+restore de canais — impacto 3 × confiança 5 × fechamento 2 × esforço⁻¹ 4 × risco⁻¹ 5 = **600**. Consumidor: admins/membros que apagam canal por engano (hoje: perda irreversível de mensagens). DoD: migração is_deleted/deleted_at, leituras filtram apagados em toda superfície (HTTP+WS), DELETE soft, POST restore, contrato prova preservação+round-trip.
- `[EV]` Execução 187: migração + modelo/repo soft + restore; messaging 13/13 em PG18 descartável com migração do zero (preservação + round-trip provados); regressões completas verdes.
- `[EV]` ACR r1 do #723 (H1 busca) corrigida: FTS ignora mensagens de canal soft-deletado (DM preservada), provas em search+messaging; suites verdes, clippy 0.

## Estado verificado — 2026-12-09 (ciclo 188 — primeiro uso sem atrito; em curso)

- Decisão 80/20 (v5 §F/3125): tema-padrão do sistema + auto-seleção de org única + erro de membro junto ao form com reuso em 1 ação — impacto 4 × confiança 5 × fechamento 3 × esforço⁻¹ 5 × risco⁻¹ 4 = **1200**. Consumidor: todo usuário em primeiro login e admins que readmitem membros. DoD: `system` como padrão sem escolha salva (salva sempre vence), 1 org → `/tasks` sem clique pelo endpoint existente, erro de submit focado no form com ação de reuso; reset por admin segue DEFER (assessment 188, item 4).
- `[EV]` Execução 188 (frontend-only): testes RED→GREEN (tema/org/conflito), Vitest server 152/152, E2E headless 4/4 (seed-flow incl. passo de conflito/reuso, pins de falha/multi-org e axe), capturas pareadas antes/depois (tema escuro do SO, auto-select, erro no form focado), gates Rust/oracle 138 intactos. Issues R6 #725–#733.
- `[EV]` ACR r1 do #734 INCORRECT (H1 subscription de tema só em `/settings`) corrigida: sync no layout raiz + fallbacks + pins E2E; reexecução local verde (E2E 4/4 no head corrigido) e CI do head anterior toda verde incl. e2e-browser advisory.


## Estado verificado — 2026-12-28 (ciclo de continuação; promoção dev→main)

- `[EV]` PR #992 (`chore/deps-latest-stable`) mergeado em `dev` em 2026-12-28T04:32:22Z (`99db20236`): frontend latest stable compatível (Vite 8.4.6, Vitest 5.1.2, Svelte 5.63, Kit 3.7, TS 6.0.3 por peer, Tailwind 4.3.5, ESLint 10.17, Unicorn 81), locks npm/Bun em paridade 0, `npm audit` 0, `Cargo.lock` sqlx 0.9.1/tokio 1.54.1 + isenções cargo-vet (430 exempted), imagem Docker `deps-v2` com 14 pacotes prod e sem npm/yarn/corepack (HTTP 200).
- `[EV]` PR #993 (`docs/state-audit-20261221`) mergeado em `dev` em 2026-12-28T05:18:03Z (`9c4e0c32b`): AGENTS corrigido (16 SECURITY DEFINER; screenshots/) + apêndice append-only 2026-12-21 em OBJETIVO/ROADMAP; kit visual MDMV e validação.
- `[EV]` PR #994 (`feature/229-factory-jobs-screen`) mergeado em `dev` em 2026-12-28T05:58:32Z (`bf2d8f2ac`): tela read-only `/factory`, proxy server-side `/api/factory-jobs` (Bearer → `/api/v1/roles/me` org:admin/* → hub com token server-only, timeout de fetch+corpo, erros sanitizados), checklist/tabela/quadro/MediaPreview acessível, 25 testes factory/201 server, MediaPreview browser, E2E+axe 4 auditorias sem achados, check/lint/build; ACR independente advisory (subagentes de contexto limpo) sem blockers [RELATO].
- `[EV]` Pacote documental da promoção preparado em `docs/media/promocao-20261228` + validação; o PR `dev → main` será aberto separadamente após o merge deste kit em `dev`; merge em `main`/deploy são Tier 4 (SWE) e permanecem `[NV]` neste registro.
- `[NV]` Integração real com o hub `factory-jobs/1` (PR do hub), deploy/pós-deploy e payload real em produção.

## Estado verificado — 2026-12-28 (spec 230: permissão granular `factory:read`)

- `[EV]` Branch `feature/230-factory-read-permission` (base `origin/dev@c164ec74c`): `Permission::FactoryRead` canônico + alias `FactoryRead` em `flora-core`, migration append-only `20261228000001_factory_read_permission.sql` faz backfill idempotente do builtin Admin, `dev-seed.sql` e `RbacService` Owner atualizados; proxy `/api/factory-jobs` e sidebar passam a exigir `factory:read`/`*` (org:admin isolado negado); editor de papéis lista 28 opções; copy 403 ajustada.
- `[EV]` Validação local: `cargo fmt`/`clippy --all-targets -D warnings`/`cargo test --workspace` verdes (flora-core 110, flora-api 57, flora-tests 43/181 ignored); DB contract RBAC 7/7 (wildcard 28 + legacy `FactoryRead`); migração local `UPDATE 1` → repetição `UPDATE 0`; Vitest server 39 arquivos/203 testes; svelte-check 0 erros; prettier full + eslint direcionado rc 0; build adapter-node; Playwright `factory-read-permission.e2e.ts` 3 passed com 2 capturas reais 1400×900; scripts CI e `cargo deny` PASS.
- `[NV]` CI/ACR do PR da spec 230 no head exato; promoção `dev → main` (PR #996) e deploy seguem Tier 4/SWE; hub `factory-jobs/1` real e PostgreSQL ≥18.7 em produção não verificados neste ciclo.

## Estado verificado — 2026-12-28 (deps de segurança Rust)

- `[EV]` Branch `chore/security-deps-20261228` (base `origin/dev@c164ec74c`): advisories primários confirmados em rustsec.org (RUSTSEC-2026-0382 patched >=0.103.16; RUSTSEC-2026-0594 patched >=0.18.3); `cargo update -p rustls-webpki -p cookie` → `0.103.17` e `0.18.4`; isenções `cargo-vet` atualizadas.
- `[EV]` Validação local: `cargo check --locked --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (0 failed), `cargo vet --locked` (430 exempted), `cargo deny check bans licenses sources` e scripts CI PASS.
- `[NV]` CI/ACR remotos no head do PR; PostgreSQL ≥18.7/Node 22.24 em produção e demais crates fora dos advisories não verificados neste ciclo.

## Estado verificado — 2026-12-28 (bug tasks-page-layout)

- `[EV]` Bug reportado pelo operador (captura `/tasks` com painel de criação e quadro lado a lado; colunas cortadas) reproduzido em `tests/e2e/tasks-layout.e2e.ts` no `adadb4b16`: `boardScrollWidth=1008` vs `boardClientWidth=507` (E2E RED) e captura `01-tasks-antes.png` 1400×900.
- `[EV]` Fix `fix/tasks-page-layout` (commits `095a0a0bd`, `d0bef340b`, `b3d82254f`): criação vira faixa compacta acima do quadro; quadro em largura total com 3 colunas flexíveis (`min-w-[260px] flex-1 basis-0`) e scroll horizontal interno em telas estreitas; cartões/cabeçalho com wrap e truncamento acessível. Validação local: E2E pós-fix `2 passed` (1400 e 900, axe sem achados, captura `02-tasks-depois.png`), svelte-check 0 erros, eslint/prettier rc 0, build adapter-node, Vitest server 39/203.
- `[NV]` CI/ACR remotos do PR da branch e suíte E2E completa no CI; PR #996 (`dev → main`) continua com required `ci-gate`/`rust-gate` verdes e `e2e-browser` verde, mas os dois `build-and-push` de staging falham no webhook Coolify 404 (Tier 4/SE, pré-existente); merge em `main`/deploy não executados pelo agente.

## Estado verificado — 2026-12-28 (spec 231 setup wizard primeira inicialização)

- **session_title:** `Flora - setup wizard primeira inicialização` · **session_id:** `orch-20261228T1630-231-setup-wizard` · **Alvo:** worktree `.specify/queue/worktrees/231-setup-wizard-first-run`, branch `feature/231-setup-wizard-first-run` (base `origin/dev@5d27e8a4a`).
- **Candidato/DoD:** `SETUP-WIZARD` (IMPLEMENTAÇÃO) — assessment `setup-wizard-first-run` `Verdict: go` conditional (6 Conditions); consumidor: operador que instala o Flora Seed em VPS vazia. Entrega: rota `/setup` em 3 etapas + `GET /api/v1/bootstrap/discovery` read-only gateado no vazio (200/no-store; 410 depois; sem segredos), redirects `/login` e `/` → `/setup`, e-mail/SMTP/CPaaS exibido como indisponível no Seed 0.1, a11y WCAG 2.2 AA.
- `[EV]` Validação local: flora-api 118 passed (8 novos), DB contracts bootstrap 15/15 (2 novos; floor 13→15), oráculo `15 floors intactos (174 total)`, Vitest server 40/210, client 8/46, e2e `setup-wizard` 4 passed com axe sem achados nas 3 etapas, check/lint/build/deny/scripts PASS; capturas reais antes/depois e kit MDMV `docs/media/setup-wizard-first-run/`.
- `[NV]` CI remoto no head do PR, ACR independente, merge em `dev` e promoção `#996 dev→main` (Tier 4 SWE) são observados após o PR; usabilidade com leitor de tela real permanece não validada.

## Estado verificado — 2026-12-29 (bug e2e-import-json-assignee)

- **session_title:** `Flora - fix e2e import json assignee` · **session_id:** `orch-20261229T0730-e2e-import-json` · **Alvo:** worktree `.specify/queue/worktrees/e2e-import-json-assignee`, branch `fix/e2e-import-json-assignee` (base `origin/dev@16c4ccd90`).
- **Candidato/DoD:** `E2E-IMPORT-ASSIGNEE` (CORREÇÃO test-only) — `e2e-browser` advisory vermelho em `#996` (`16c4ccd90`) e no PR #1002 sempre em `workspace-import-json.e2e.ts:127`: o import JSON conclui (`toast 2 tarefa(s) importada(s)`), o `GET /api/v1/tasks` do refresh recebe 429 do limiter geral mono-IP (100 req/60 s) e o teste falhava em 5 s. Helper `expectTaskTitleVisible` aguarda/recarrega até 12× (3 s + 4 s + reload) após o toast, mantendo asserções de UI/SQL.
- `[EV]` Evidência local: artefato playwright-report com snapshot (alert 429 + toast + quadro stale); arquivo isolado pós-fix `4 passed (32,7 s)`; testes 14–16 passaram sob o limiter em 2 execuções locais da suíte completa; `bun run check` 0 erros (1 warning legado); prettier ok; eslint do arquivo rc 0; diff +22/−3 restrito ao teste.
- `[NV]` CI remoto (`ci-gate`/`rust-gate`/`e2e-browser`) e ACR independente no head do PR, merge em `dev` e re-babysit de `#996` observados ao vivo após o PR; `build-and-push` (webhook Coolify 404) segue Tier 4/SE.
