# Research — `setup-wizard-first-run`

- **Slug**: `setup-wizard-first-run`
- **Data**: 2026-12-28
- **Evidence confidence (overall)**: high (4 eixos, fontes primárias oficiais + leitura local do código; rotulagem de proveniência e testes com operador real seguem `[NV]`/`[INF]`)

## Camada por eixo

| Eixo | Pergunta decisória | Responsável | NCs | Selos |
|---|---|---|---|---|
| `axis-1-prior-art-onboarding` | Como ferramentas OSS self-hosted fazem o primeiro setup (auto-detecção, sugestões, orientação, travas) e quais armadilhas evitar? | subagente general (web) | NC-1, NC-3 | `[EV]` fontes oficiais; `[NV]` datas ausentes |
| `axis-2-smtp-cpaas-domain-detection` | O que dá para auto-detectar/sugerir em SMTP/CPaaS/domínio sem dependência pesada ou violar privacidade? | subagente general (web) | NC-1, NC-2 | `[EV]` docs de provedores + RFCs; `[NV]` Brevo/Mailtrap hosts |
| `axis-3-ux-a11y-svelte-wizard` | Que padrões de UX/AA tornam um wizard Svelte 5 amigável e distinguem valor detectado de digitado? | subagente general (web) | NC-3 | `[EV]` WCAG 2.2/GOV.UK/USWDS/Svelte; `[INF]` rótulos de proveniência |
| `axis-4-discovery-endpoint-security` | Que restrições de segurança valem para endpoint público pré-setup? | subagente general (web) | NC-3 | `[EV]` OWASP + CVEs/advisories; `[INF]` síntese |
| `explore-code-surfaces` | Quais superfícies de código, testes e gates o wizard toca? | subagente explore (local) | NC-1..3 | `[EV]` leitura do disco |

**Destino das NC**:
- **NC-1** → respondida: auto-detecção viável e útil é a do ambiente/requisição (origem/host/URL base/CORS + capacidades de config), não de credenciais de terceiros; sugestão de nome de organização pelo host. `[EV]` axis-1/2 + código local.
- **NC-2** → respondida: Flora Seed 0.1 **não implementa** e-mail/SMTP/CPaaS (sem seção de config, sem `lettre` em uso, sem consumidor). Detecção MX sugere provedor de *caixa postal*, não de envio; credenciais/CPaaS nunca são detectáveis. Decisão: mostrar honestamente `indisponível` + orientação de domínio; derivações MX/SPF/DKIM/DMARC e teste SMTP ficam `DEFER` com gatilho nomeado. `[EV]` axis-2 + código local.
- **NC-3** → respondida: endpoint só existe enquanto instalação vazia (410 depois), payload allowlist sem segredos, `Cache-Control: no-store`, sem confiar em `X-Forwarded-*` além de `trusted_proxy_hops` (e só como sugestão, nunca autorização); wizard linear de 3 etapas com erro resumido + inline, `role=status` para detecção, sem cor única, foco gerenciado e metas ≥24 px. `[EV]` axis-3/4; `[NV]` teste com leitor de tela real.

## Users & Demand

- **Consumidor primário**: o operador que instala o Flora em VPS própria (Seed). Hoje a instalação vazia mostra o cartão de bootstrap embutido na tela de login (`apps/frontend/src/routes/(auth)/login/+page.svelte`), com 3 campos e nenhum diagnóstico do ambiente; o operador precisa descobrir sozinho onde/configurar `FLORA_APP__BASE_URL`, `FLORA_APP__CORS_ORIGINS`, OIDC, storage, busca, tempo real e HITL. — [source: `sources/` (explore-code-surfaces; leitura local)] (confidence: high)
- A demanda é declarada pelo operador nesta sessão ("Na primeira inicialização, abrir tela de configuração o mais amigável possível..."), não medida por pesquisa de usuários; o comportamento observável do produto (bootstrap sem detecção) confirma a lacuna. — `[INF]`/ASSUMPTION (confidence: medium)
- Prior art confirma que os operadores self-hosted esperam pré-preenchimento e orientação (Nextcloud autoconfig, Gitea `/install` pré-preenchido, Mattermost Site URL a partir da URL do browser, Home Assistant onboarding em passos). — [source: axis-1 §2, §5] (confidence: high)

## Prior Art

- **Nextcloud**: wizard de página única; `autoconfig.php` pré-preenche e colapsa seções; valida DB/arquivo; `CAN_INSTALL` + `installed`; `trusted_domains`/`overwriteprotocol`. [S3,S4] `[EV]`
- **Gitea/Forgejo**: `/install` pré-preenchido do ambiente; `INSTALL_LOCK`; `PUBLIC_URL_DETECTION=auto` (Host/X-Forwarded-Proto) com fallback `ROOT_URL`. [S5,S6,S17] `[EV]`
- **Mattermost**: primeiro usuário vira admin; onboarding pós-registro; passo de Site URL novo (PR #40033, 2026-11) pré-preenche URL do browser com avisos de loopback/IP. [S11,S12] `[EV]`
- **Home Assistant**: onboarding em 3 passos, retomável, endpoints não autenticados na janela (risco CVE-2026-64825 corrigido). [S9,S10] `[EV]`
- **Ghost/Mastodon/GitLab/Coolify/Zitadel**: CLI/config-first ou wizard + script; e-mail deixado para depois no Ghost (não bloqueia o primeiro run); Coolify avisa que o primeiro visitante vira admin (janela de 10 min); Zitadel documenta domínio exato como erro nº1 de deploy. [S7,S8,S13,S14,S16,S1,S2] `[EV]`
- **Nenhum** dos precedentes fetched documenta um painel genérico de "configurado/faltando" pós-setup dentro do wizard; usa-se task list ou telas de admin. `[NV]` (gap do axis-1 §5).

## Market & Context

- Custo de não fazer: instalação nova exibe um formulário sem contexto; operador erra `base_url`/CORS/domínio (erro nº1 recorrente atrás de proxy reverso) e não sabe quais integrações opcionais estão ativas. [source: axis-1 §6, §7; código local] (confidence: high)
- Padrões convergem: pré-preencher o que é seguro, mostrar a origem, deixar editável; não bloquear o primeiro run em integrações opcionais (e-mail/OIDC/S3/Meilisearch/Valkey); travar/wizard com predicado explícito de "já configurado". [source: axis-1 §2–§5] (confidence: high)
- Para uma instalação Seed (Postgres + Flora), busca é Postgres FTS por padrão (`search.enabled=false` → fallback PG) e tempo real é hub in-process sem Valkey; o wizard deve explicar isso como padrão saudável, não como erro. [source: código local; `config/search.rs`, `config/messaging.rs`] (confidence: high)

## Data & Constraints

- **Backend atual**: `POST /api/v1/bootstrap` público, uma vez (advisory lock + contagem `flora_count_non_system_organizations()` via SECURITY DEFINER); `GET /api/v1/bootstrap/status` retorna `{available: bool}` com `Cache-Control: no-store`; `validate_request` valida nome/e-mail/slug; `PasswordService::validate_password` mínimo 15/1024+complexidade. [source: `flora-api/src/routes/bootstrap.rs`] `[EV]`
- **Config (8 seções)**: `app` (base_url, cors_origins, trusted_proxy_hops default 0), `bootstrap`, `database`, `hitl`, `oidc`, `search`, `storage`, `messaging`; sem seção de e-mail/SMTP; `lettre = "0.11"` consta no workspace `Cargo.toml` sem uso e ausente do `Cargo.lock`. [source: `flora-core/src/config/*`, `Cargo.toml`] `[EV]`
- **Segurança**: rate limit global 100/60s + classe Bootstrap 5/60s em `/bootstrap`; CORS exact-origin allowlist com credenciais; `trusted_proxy_hops=0` faz headers de forwarded serem ignorados para IP; `Origin` de não-browser é forjável → só defesa em profundidade. [source: `rate_limit.rs`, `cors.rs`, `config/app.rs`; axis-4] `[EV]`
- **Payload de descoberta**: allowlist fechada de booleanos/valores públicos não secretos; nunca DSN, chaves JWT/S3/OIDC secret, hostnames internos, stack traces; `Cache-Control: no-store`; `410 Gone` após instalação (não vaza dados); sem confiar em `Host`/`X-Forwarded-*` como decisão (só sugestão). [source: axis-4 §2–§4] `[EV]`+`[INF]`
- **SMTP/CPaaS**: MX identifica provedor de caixa postal (Google `smtp.google.com`, M365 `*.mail.protection.outlook.com`), não o CPaaS de envio; credenciais e domínio verificado não são inferíveis; `lettre::test_connection()` é NOOP (não valida auth). [source: axis-2 §1, §5] `[EV]`
- **Frontend**: Svelte 5 runes forçados, SvelteKit 3.7, Tailwind 4, primitivos `ui/{card,button,input,label,badge,alert,...}`, `PasswordGeneratorField` acessível, i18n pt-BR plano; sem componente Field/Step/Wizard; rotas `(auth)` sem layout próprio. [source: explore; `apps/frontend/src/lib/components/ui`] `[EV]`
- **Gates**: `rust.yml` floors DB (`bootstrap` 13) espelhados em `check_gate_integrity.py` (`FLOORS`); adicionar teste `#[ignore]` `db_` exige atualizar `rust.yml` + `FLOORS`; `ci.yml` exige server+client unit, check, lint, build; e2e `e2e-browser` roda Playwright + axe WCAG 2.2 AA. [source: explore; `scripts/ci/check_gate_integrity.py`] `[EV]`

## Evidence Against the Idea

- **Risco de takeover na janela pré-setup**: CVEs recentes (Nginx-UI CVE-2026-42222, InvoicePlane, MODX, OctoPrint, ci4ms) mostram que qualquer superfície pública antes do setup vira alvo; a mitigação real é estado durável + lock; um endpoint **read-only** não adiciona superfície de escrita, mas qualquer payload precisa ser mínimo e a recomendação de loopback/token fora-de-banda fica registrada como risco/`DEFER`. [source: axis-4 §1, §5] `[EV]`
- **Auto-detecção erra atrás de proxy**: `Host`/`X-Forwarded-Proto` podem estar errados ou forjados; por isso valores detectados são apenas *sugestões editáveis*, nunca decisões de segurança nem persistidos silenciosamente. [source: axis-1 §6/§7; axis-4 §3] `[EV]`
- **Smith/CPaaS não é detectável de forma confiável**: MX não revela o provedor de envio nem credenciais; DoH externo vaza domínio do operador a terceiros e falha em ambientes offline; teste SMTP é SSRF-shaped e não prova entrega. [source: axis-2 §1/§4/§5] `[EV]`+`[INF]`
- **Acessibilidade**: stepper visual nem sempre ajuda; `role=alert` por padrão no `ui/alert` não deve carregar detecção não urgente; badge 20 px não serve como alvo principal de link (2.5.8). [source: axis-3 §A/§B/§D] `[EV]`
- **Nenhum teste de usabilidade com operadores Flora foi executado**; rótulos de proveniência são `[INF]` ancorados em WCAG/GOV.UK/USWDS. `[NV]`

## Gaps & Open Questions

- `[NV]` Teste com leitor de tela real (NVDA/VoiceOver) e teste de usabilidade com operadores Flora.
- `[NV]` Datas de publicação de várias páginas oficiais (WCAG/GOV.UK/Svelte) não exibidas; acesso 2026-12-28.
- `[NV]` Versões/hosts exatos de alguns provedores (Brevo, Mailtrap, SES, Mailgun EU) e compatibilidade `lettre`/`deny.toml` — irrelevante enquanto e-mail estiver `DEFER`.
- `[NV]` Comportamento de `axe-core` 4.14.1 para target-size 2.5.8 não verificado; medição manual em revisão.
- Nenhuma pergunta bloqueante aberta para o escopo recomendado; os `[NV]` restantes não carregam o veredito.

## Sources

Arquivos de evidência por eixo (fontes completas com URLs e selos):

- `sources/axis-1-prior-art-onboarding.md` — 18 fontes oficiais (GitLab, Nextcloud, Gitea/Forgejo, Ghost, Home Assistant, Mattermost PR #40033, Zitadel, Mastodon, Coolify).
- `sources/axis-2-smtp-cpaas-domain-detection.md` — 23 fontes (Google Workspace, Microsoft Learn, Resend, Postmark, Mailgun, SMTP2GO, AWS SES, Mailtrap, Cloudflare/Google DoH, RFC 7489/7208/6186, docs.rs lettre/hickory-resolver).
- `sources/axis-3-ux-a11y-svelte-wizard.md` — WCAG 2.2 Understanding, WAI tutorials, GOV.UK Design System, USWDS, SvelteKit accessibility docs + evidência local (`[L1]–[L11]`).
- `sources/axis-4-discovery-endpoint-security.md` — OWASP API Top 10 2023/Cheat Sheets, GHSA/CVE (Nginx-UI CVE-2026-42222, InvoicePlane, MODX, Xeams, OctoPrint, ci4ms, Home Assistant CVE-2026-64825, AzuraCast) + código local.

Leitura local (explore, 2026-12-28): `flora-api/src/routes/bootstrap.rs`, `flora-api/src/routes/mod.rs`, `flora-api/src/state/app_state.rs`, `flora-core/src/config/*`, `flora-core/src/error.rs`, `apps/frontend/src/routes/(auth)/login/+page.svelte`, `apps/frontend/src/lib/i18n/pt-BR.ts`, `apps/frontend/src/lib/components/ui/*`, `flora-tests/src/contract/bootstrap.rs`, `apps/frontend/tests/e2e/*`, `.github/workflows/{rust,ci}.yml`, `scripts/ci/check_gate_integrity.py`.
