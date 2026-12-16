# ADR-0008 — Zitadel/passkey: deferimento no Flora e quatro gates de reentrada

**Data**: 2026-11-22 · **Status**: Aceito (deferimento) · **Origem**: item MINOR do INBOX autorizado pelo SE

## Contexto

O Flora já usa OIDC PKCE S256 com `state`/`nonce` server-side, validação de ID token via JWKS e sessões em DB com `jti` revogável. A autenticação de **máquina** e o não-repúdio de decisões humanas não estão implementados. O plano multiagente propõe service accounts Zitadel (RFC 7523) e passkeys/WebAuthn; não há provedor configurado no Seed e não há evidência de que o Zitadel self-hosted esteja disponível no ambiente do projeto.

## Decisão

**DEFER**. Manter PKCE + sessão DB como autoridade no Seed. Não prometer não-repúdio, assinatura de operador ou identidade de agente sem WebAuthn verificada. Nenhuma dependência, endpoint ou credencial nova é adicionada por este ADR.

## Quatro gates de reentrada

1. **Provedor**: Zitadel self-hosted com descoberta OIDC, JWKS e issuer/audience validados em runtime; `[NV]` até configuração real.
2. **Humanos**: registro e verificação de passkey/WebAuthn (attestation, origin, `userVerification`) no fluxo de login — somente então é possível falar em não-repúdio.
3. **Máquinas**: service accounts com Private Key JWT (RFC 7523) e `aud` igual ao issuer identifier do authorization server, conforme RFC 10070 (nov/2026); segredos em `.tokens/` 0o600, nunca no LLM.
4. **Auditoria**: recibo HITL emitido pelo Flora (`HitlReceiptPort`, ciclo 106) com aprovação ligada ao principal WebAuthn verificado, `jti`, `exp`, hash do payload e trilha append-only — antes disso, o HMAC simétrico prova apenas integridade e posse da chave compartilhada, **não** identidade do operador, autenticidade de origem ou não-repúdio humano.

## Consequências

RBAC humano permanece; `cedar-policy` para máquinas é tratado no assessment como ADAPT futuro, não como dependência deste ADR. Rollback é simples: nenhuma mudança de código foi feita.

## [NV]

Disponibilidade do Zitadel, registro de passkeys, RFC 10070 no deployment específico e execução em staging/produção.

## Emenda — 2026-12-15 (gate 1 no Seed: Zitadel Cloud FREE)

- **O que muda:** somente o local do provedor no gate 1. O texto original
  pede "Zitadel self-hosted com descoberta OIDC, JWKS e issuer/audience
  validados em runtime"; a partir desta emenda, no Seed o gate 1 é satisfeito
  por **Zitadel Cloud no plano Free**, desde que descoberta, JWKS e
  issuer/audience continuem validados em runtime — comportamento já
  implementado no Flora (`flora-api/src/oidc.rs`: `fetch_discovery` com
  igualdade de issuer, `fetch_jwks` a partir da discovery, verificação de
  assinatura e das claims `iss`/`aud`/`exp`/`nonce` antes de emitir sessão).
- **Por que:** decisão do operador registrada no ledger da sessão Flora
  (`.specify/queue/concurrency.jsonl`, ts `2026-12-13T12:28:09Z`, "Q4 Zitadel
  Cloud FREE staging"). O plano Free público do fornecedor atende staging e o
  Seed enxuto sem acrescentar um serviço autogerido (Postgres, chaves e backup
  do self-hosted) à mesma VPS. Fonte primária consultada em 2026-12-14:
  <https://zitadel.com/pricing> (Free = 100 Daily Active Users, US$0).
- **O que não muda:** os gates 2 (passkey/WebAuthn), 3 (service accounts
  RFC 7523/RFC 10070) e 4 (recibo HITL ligado ao principal WebAuthn) seguem
  intactos e bloqueando qualquer alegação de não-repúdio. O fallback de senha
  local permanece como recuperação, e nenhum `idp_org_claim` é ativado por
  esta emenda (a seleção de organização segue o fluxo existente).
- **Reavaliação:** self-hosted volta à mesa quando algum dos gates 2–4 for
  ativado ou o uso superar o limite do plano Free — por decisão nova
  registrada, nunca por troca silenciosa de configuração.
- **Estado probatório:** esta emenda **não** declara IdP ativo. O provedor
  segue `[NV]` até o operador provisionar instância e aplicação confidencial
  PKCE, registrar os redirects exatos de staging e produção (`/callback` e
  post-logout) e depositar `FLORA_OIDC__ISSUER_URL`, `FLORA_OIDC__CLIENT_ID`
  e `FLORA_OIDC__CLIENT_SECRET` no cofre; a prova é a discovery ao vivo mais
  um callback ponta a ponta bem-sucedido, registrados em evidência própria.
