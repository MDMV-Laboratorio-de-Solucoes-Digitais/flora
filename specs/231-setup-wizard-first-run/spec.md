# Feature Specification: Primeira configuração guiada com descoberta automática

**Feature Branch**: `feature/231-setup-wizard-first-run`
**Created**: 2026-12-28
**Status**: Implemented
**Upstream**: assessment `.specify/assessments/setup-wizard-first-run/decision.md` (`Verdict: go`, `Go scope: conditional` — R1 satisfeito com as 6 Conditions) e pedido do operador de 2026-12-28.

## User Scenarios

1. **Primeira inicialização**: operador acessa `/` ou `/login` de uma instalação vazia e é levado a `/setup`, uma tela de configuração em pt-BR que mostra o que foi detectado automaticamente (domínio/origem, URL base/CORS aderentes, nome sugerido da organização, estado de cada integração) antes de pedir qualquer dado.
2. **Mínimo de trabalho manual**: o nome da organização vem preenchido pela sugestão do host; o operador só ajusta o que deseja (nome, e-mail do admin, senha com gerador existente); o que precisa de atenção ganha orientação com trecho de ambiente copiável.
3. **Honestidade sobre o que não existe**: e-mail/SMTP/CPaaS aparece como indisponível nesta versão (Seed 0.1), com orientação de domínio/URL base/CORS e sem variável de ambiente inventada.
4. **Revisão e criação**: o operador revisa organização/e-mail/senha em um resumo com links "Alterar" e cria o workspace; a sessão é autenticada e o app segue para `/tasks` como no bootstrap atual.
5. **Instalação já configurada**: `/setup` redireciona para `/login`; `GET /api/v1/bootstrap/discovery` responde `410 Gone` sem dados de configuração.

## Functional Requirements

- **FR-001 (descoberta)**: `GET /api/v1/bootstrap/discovery` MUST ser público (sem auth), responder `200` com `Cache-Control: no-store` e payload JSON enquanto a instalação estiver vazia, e `410 Gone` (sem `detected`/`checks`) quando já houver organização não-sistema. Nenhuma nova escrita é criada; `POST /api/v1/bootstrap` e `GET /api/v1/bootstrap/status` mantêm o contrato atual.
- **FR-002 (payload allowlist)**: a resposta MUST conter apenas `detected{request_origin, request_host, cross_origin, host_kind, suggested_organization_name}` e `checks[]` com `{id, status, current, suggested}` para os ids `public_url, cors_origin, local_password_login, oidc, database, storage, search, realtime, hitl, email`; `status ∈ {ok, needs_attention, optional, unavailable}`; NEVER incluir segredos/DSN/JWT/client secret/S3 secret/hmac/stack trace/valores internos.
- **FR-003 (detecção)**: `request_origin` MUST preferir o header `Origin` válido (`http`/`https`, sem userinfo) e cair para `Host` (esquema `https` só via `X-Forwarded-Proto` quando `trusted_proxy_hops > 0`, senão `http`); `X-Forwarded-*` MUST ser ignorado com `trusted_proxy_hops = 0`; `host_kind ∈ {local, ip, domain}`; `suggested_organization_name` MUST sair do host (domínio: primeiro rótulo útil, `-`/`_` viram espaço, capitalizado, ≤60 chars; local/IP/None → `Flora`).
- **FR-004 (checks)**: `public_url` comparado por host+porta (host local nunca acusa; domínio divergente → `needs_attention` com `suggested` = origem do `Origin` ou `{esquema_do_base_url}://{request_host}`); `base_url` malformado/credenciado nunca é ecoado (`current: null`, `needs_attention`); `cors_origin` só avalia quando há `Origin` (na lista exata → `ok`; fora → `needs_attention` + `suggested`); `local_password_login` `needs_attention` só se desabilitado sem OIDC; `oidc` `ok` só com issuer+client_id+client_secret preenchidos senão `optional` (current=issuer; evita falso positivo dos defaults); `database` `ok`; `storage` `ok` para `local` ou S3 completo, `needs_attention` para S3 incompleto ou backend desconhecido; `search`/`realtime` refletem a capability de runtime (`ok` para `meilisearch`/`valkey` ligados; senão `optional` com `postgres`/`in_process`); `hitl` `ok`/`optional`; `email` sempre `unavailable`.
- **FR-005 (rota `/setup`)**: MUST existir `(auth)/setup` com wizard em 3 etapas (Ambiente detectado → Organização e administrador → Revisão e criação), título distinto por etapa, indicador textual "Etapa X de 3", busca de descoberta ao montar, `410` ⇒ `goto('/login')`, erro de rede ⇒ mensagem pt-BR + "Tentar novamente" sem criar dados.
- **FR-006 (primeira execução)**: `/login` MUST redirecionar para `/setup` quando `GET /api/v1/bootstrap/status` retornar `available: true` (fetch não-ok/rede/`available:false` ⇒ permanece no login); a landing `(marketing)/+page.svelte` MUST redirecionar para `/setup` quando disponível (mantendo `hostRouting`); `/setup` MUST redirecionar para `/login` quando `410`/não-vazio.
- **FR-007 (formulário e revisão)**: o nome da organização MUST iniciar com a sugestão detectada e exibir proveniência (Detectado automaticamente / Editado por você) em texto+ícone; e-mail do admin e senha (com `PasswordGeneratorField`, regra de senha gerada/copiada/confirmada) iguais ao bootstrap atual; validação client-side (`novalidate`) com resumo de erros focado (`role=alert`, `tabindex=-1`) + mensagens inline idênticas + `aria-invalid`/`aria-describedby`; etapa 3 revisa os dados com "Alterar" e envia `POST /api/v1/bootstrap` com o mesmo body (`organization_name`, `admin_email`, `admin_password`), autentica via `authState.login` e segue `/tasks`; `409` mostra conflito com ação para `/login`.
- **FR-008 (descoberta na UI)**: a etapa 1 MUST listar os checks com título, status em ícone+texto (nunca só cor), detalhe e, quando `needs_attention`, o trecho de ambiente copiável (`FLORA_APP__BASE_URL=...` / `FLORA_APP__CORS_ORIGINS=[...]`); anúncio da detecção em `role="status"` (`aria-live="polite"`), botão "Verificar novamente".
- **FR-009 (e-mail/SMTP/CPaaS)**: a UI MUST exibir o check `email` como indisponível com orientação honesta de que o envio ainda não existe no Seed 0.1, sem prometer detecção ou variável inexistente; a orientação de domínio (host/origem detectados, URL base/CORS) MUST estar visível junto dos checks de domínio.
- **FR-010 (i18n e a11y)**: todo texto visível e `aria-*` novos MUST estar em `pt-BR.ts` via `t[...]`/`format`; proveniência em hint + badge com `aria-hidden` nos ícones; foco gerenciado ao mudar de etapa/erro sem `autofocus`; alvos interativos ≥24 px; nenhum uso de `t[...]` dinâmico sem tabela tipada; axe WCAG 2.2 AA sem achados em `/setup`.
- **FR-011 (testes)**: testes unitários Rust cobrem o builder/parsers (local, domínio, IP, `Origin` vs `Host`, forwarded ignorado/aceito, CORS ok/negado, base_url ok/divergente, OIDC/lockout, S3, allowlist sem segredos); contrato DB cobre `200` vazio + `no-store` + sem segredos + `410` após bootstrap/org existente (floor `bootstrap` 13→15 em `rust.yml` e `check_gate_integrity.py`); testes TS unitários cobrem validação/guarda/mapeamento/snippets; spec browser do wizard/redirect; e2e+axe do `/setup` com fixtures.
- **FR-012 (documentação e entrega)**: artefatos SDD (`spec/plan/tasks/checklist/analyze/converge`), `.specify/validations/231-setup-wizard-first-run/{test-roadmap,evidence,validate}.md`, `.specify/releases/231-setup-wizard-first-run/release.md`, kit de mídia MDMV `docs/media/setup-wizard-first-run/` com PNG 1400×900 + screenshots reais antes/depois, PR didático em `dev` com issues/PR body e tríade.

## Success Criteria

- Instalação vazia: `/` (host público) e `/login` levam a `/setup`; wizard conclui a criação e cai em `/tasks`; instalação configurada: `/setup` → `/login` e discovery `410`.
- Payload de descoberta contém somente allowlist, nunca segredos; `Cache-Control: no-store` em `200`/`410`.
- Zero achados axe WCAG 2.2 AA no `/setup`; suítes Rust/frontend verdes; gate `check_gate_integrity.py` verde com floor `bootstrap` 15 (total 174).
- PR em `dev` com CI verde no head, roteiro/evidência, ACR independente, mídia MDMV e promoção `dev→main` babysitada até GREEN.

## Out of Scope / Rollback

- Sem SMTP/CPaaS/DNS/MX, sem persistência de config, sem token de bootstrap, sem mudança em `POST /bootstrap`, probe de 16 funções, CORS default ou schema.
- Rollback: reverter os commits da branch; nenhum estado persistido novo (o endpoint e a rota somem); dados de bootstrap existentes permanecem intactos.
