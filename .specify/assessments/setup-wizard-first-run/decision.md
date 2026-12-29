# Decision — `setup-wizard-first-run`

- **Slug**: `setup-wizard-first-run`
- **Decided**: 2026-12-28
- **Verdict**: `go`
- **Go scope**: `conditional`
- **Artifacts reviewed**: `intake.md` (presente), `research.md` (presente), `problem.md` (presente), `concept.md` (presente, `Recommended option: A`), `decision.md`
- **Concept**: `.specify/assessments/setup-wizard-first-run/concept.md@2026-12-28`

## Scorecard

| Critério | Nota | Âncora (1 linha) |
|---|---|---|
| Problem validity | adequate | Bootstrap atual é cartão no login sem diagnóstico/orientação (`[EV]` código local); demanda declarada do operador, sem pesquisa de usuário. |
| Evidence strength | adequate | 4 eixos com fontes primárias (WCAG/GOV.UK, OWASP/CVEs, docs de provedores, prior art) + leitura local; usabilidade/peso de rótulos segue `[NV]`. |
| Value vs cost of inaction | adequate | Reduz retrabalho e erros de `base_url`/CORS/domínio atrás de proxy (erro nº1 no prior art) com 1 endpoint read-only + 1 rota. |
| Feasibility/appetite fit | adequate | Caber em `medium`: sem dependência/migration; reaproveita `POST /bootstrap`, primitivos UI e `PasswordGeneratorField`; mexer em floor DB exige atualizar `rust.yml`+`FLOORS`. |
| Strategic fit | adequate | Alinha "operável em VPS barata sem intervenção além da configuração inicial" (constituição II) e o pedido explícito do operador. |
| Risk posture | adequate | Endpoint read-only só enquanto vazio, allowlist sem segredos, `no-store`, 410 depois; auto-detecção é sugestão editável; SMTP/CPaaS `DEFER` honesto. |

Trava do `go`: Problem validity ≥ adequate ✔ · Evidence strength ≥ adequate ✔ · `Recommended option ≠ none` (A) ✔.

## Matriz de disposições

Contagem: **ADOPT 7 · ADAPT 1 · DEFER 3 · REJECT 3** (divergência com o veredito geral: os DEFER/REJECT ficam fora do shape recomendado; o `go` condicional cobre ADOPT/ADAPT com condições).

| # | Item | Disposition | V | P | D | I | Justificativa (1 linha) |
|---|---|---|---|---|---|---|---|
| 1 | Rota dedicada `/setup` em 3 etapas (diagnóstico → organização/admin → revisão/criar) substituindo o cartão inline do login | ADOPT | A | A | A | A | Tela própria é o pedido explícito e reduz mistura login/criação. |
| 2 | `GET /api/v1/bootstrap/discovery` read-only, só enquanto vazio (`410` depois), allowlist sem segredos, `Cache-Control: no-store` | ADOPT | A | A | A | A | Fornece dados reais do ambiente sem nova escrita; padrão de status já existe. |
| 3 | Detecção de origem/host/URL base/CORS e sugestão de nome da organização a partir da requisição (sugestão editável, nunca decisão) | ADOPT | A | A | A | A | Pré-preenchimento é o padrão (Nextcloud/Gitea/Mattermost) e evita erro de domínio. |
| 4 | Checklist de capacidades (auth local/OIDC, banco, storage, busca Postgres/Meilisearch, tempo real in-process/Valkey, HITL) com status e snippet de ambiente copiável | ADOPT | A | A | A | A | Mostra configurado vs opcional vs precisa de atenção e orienta com mínimo esforço. |
| 5 | Contrato de acessibilidade WCAG 2.2 AA do fluxo (erro resumido+inline, `role=status`, ícone+texto, foco, títulos por etapa, sem `autofocus`, alvos ≥24 px) | ADOPT | A | A | A | A | Constituição exige AA; axe nos gates e padrões GOV.UK/WAI reduzem retrabalho. |
| 6 | Redirecionar primeira execução: `/login` vazio → `/setup`; landing vazia → `/setup`; `/setup` configurado → `/login` (respeitando `hostRouting`) | ADOPT | A | A | A | A | "Na primeira inicialização, abrir tela de configuração" sem quebrar hosts internos. |
| 7 | E-mail/SMTP/CPaaS exibido como `indisponível` no Seed 0.1 + orientação de domínio/URL base/CORS (sem inventar env vars) | ADAPT | A | A | A | A | Honestidade: não há seção/consumidor de e-mail; orienta domínio sem simular detecção. |
| 8 | Testes: unit Rust do builder de descoberta, contrato DB novo (floor 13→14), unit TS da lógica, spec browser do wizard/login, e2e+axe com fixtures e capturas reais | ADOPT | A | A | A | A | TDD e cobertura determinística sem depender de rede/serviços opcionais. |
| 9 | Detecção MX/DNS (provedor de caixa postal, SPF/DKIM/DMARC) via DoH local/externo | DEFER | A | B | B | B | Trigger: existir envio de e-mail com consumidor e seção de config; DoH externo vaza domínio e falha offline. |
| 10 | Presets de CPaaS + botão "testar SMTP" (auth/envio de teste) | DEFER | B | A | B | B | Trigger: idem #9; teste SMTP é SSRF-shaped e `lettre::test_connection()` não valida credenciais. |
| 11 | Guarda de bootstrap fora-de-banda (token/loopback-only) para `POST /bootstrap` | DEFER | A | A | B | A | Trigger: exposição pública da janela de instalação ou política Tier 4 dedicada; muda comportamento/contrato atual. |
| 12 | Persistir configuração de ambiente pelo wizard ou novo endpoint de escrita de config | REJECT | B | A | B | B | Sem consumidor/segurança; expande superfície de escrita e não é reversível de fato. |
| 13 | Escrita automática de registros DNS / integração com registradores | REJECT | B | B | B | B | Fora do Seed; risco de alterar zona do cliente; orientação copiável já resolve. |
| 14 | Senha de admin padrão/fixa (estilo Zitadel `Password1!`) ou admin sem senha | REJECT | A | A | B | B | Violaria política de senha (15–1024+complexidade) e constituição; gerador existente fica. |

## Conditions

O `go` condicional satisfaz R1 somente se o specify carregar estas condições como requisitos verificáveis:

1. **Descoberta read-only e fechada**: `GET /api/v1/bootstrap/discovery` responde somente enquanto a instalação está vazia (`200` + `Cache-Control: no-store`), responde `410` (sem payload de config) depois, e devolve apenas allowlist de booleanos/valores públicos não secretos (sem DSN/JWT/segredos/OIDC secret/hostnames internos/stack traces). Nenhuma escrita nova; `POST /api/v1/bootstrap` permanece o único caminho de criação, com o mesmo contrato/guard.
2. **Sugestão, não autoridade**: origem/host/sugestões derivados da requisição são apenas editáveis/labels; `X-Forwarded-Proto` só é consumido quando `trusted_proxy_hops > 0`; nenhum header controla auth, redirect, CORS ou persistência. CORS/`base_url` só geram status `needs_attention` com origem real e nunca falso positivo para mesma origem/local.
3. **Fluxo de primeira execução**: instalação vazia abre `/setup` (a partir de `/login` e da landing; hosts internos via `hostRouting`); `/setup` já configurado redireciona a `/login`; o wizard cria via `POST /api/v1/bootstrap`, autentica a sessão e segue a `/tasks` com validação/erros atuais preservados; e-mail/SMTP/CPaaS aparece como `unavailable` com orientação honesta, sem variável inventada.
4. **Acessibilidade e i18n**: todo texto visível em pt-BR via `t['...']`; erros com resumo focado + mensagem inline idêntica + `aria-invalid`/`aria-describedby`; detecção em `role="status"`; proveniência com ícone+texto (nunca só cor); alvos ≥24 px; título distinto por etapa; sem `autofocus`; axe WCAG 2.2 AA do `/setup` sem achados.
5. **Provas determinísticas**: testes unitários Rust da detecção (incl. spoof/forwarded/local/proxy), contrato DB do gate (vazio→200; depois→410; sem campos secretos; `no-store`) com floor atualizado em `rust.yml`+`check_gate_integrity.py`; testes TS unitários da lógica/mapeamento; spec browser do wizard e do redirect do login; e2e+axe com fixtures + capturas reais em `.specify/validations/231-setup-wizard-first-run/`.
6. **Entrega**: PR didático em `dev` com mídia MDMV (kit `docs/media/setup-wizard-first-run/`), roteiro/evidência, validate/release R4/R7, ACR independente e CI verde no head exato; promoção `dev→main` apenas babysitada até GREEN e escalada ao SWE (nunca mesclada pelo agente).

## Handoff (mínimo)

- **Problema**: instalação vazia expõe bootstrap sem diagnóstico nem orientação; operador caça o estado do ambiente e erra domínio/URL base/CORS.
- **Conceito recomendado**: A — rota `/setup` em 3 etapas + `GET /api/v1/bootstrap/discovery` read-only gateado no vazio, reaproveitando `POST /api/v1/bootstrap`; e-mail/SMTP/CPaaS honesto como indisponível (MX/CPaaS `DEFER`).
- **Dentro do escopo**: discovery endpoint + testes, wizard acessível, redirecionamentos de primeira execução, i18n, kit de mídia/screenshots, evidencias R4/R7/PR.
- **Fora do escopo**: envio/e-mail/SMTP/CPaaS/DNS, persistência de config, token de bootstrap, mudanças de contrato/probe/CORS, redesign de login/landing, multi-idioma.
- **Sucesso**: fluxo de primeira execução em pt-BR com pré-preenchimento e status claros; 0 segredo em payload; 410 após setup; WCAG 2.2 AA/axe limpo; CI+ACR verdes; PR promoção babysitado.
- **Unknowns carregados**: usabilidade/leitor de tela reais (`[NV]`), rótulos de proveniência (`[INF]`), datas de páginas oficiais (`[NV]`), `axe` target-size (`[NV]`).
