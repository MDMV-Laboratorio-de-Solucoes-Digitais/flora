# Feature Specification: Trusted proxy hops no rate limiting

**Feature Branch**: `feature/162-trusted-proxy-rate-limit`
**Created**: 2026-12-06
**Status**: Draft
**Input**: Correção do gap `ROADMAP.md:421` — headers spoofáveis não decidem o bucket do rate limiter.

## User Scenarios & Testing

### User Story 1 - Login atrás de proxy não é burlável por XFF rotacionado (Priority: P1)

Como operadora do Seed (Coolify na frente), quero que tentativas de login do mesmo cliente real caiam no mesmo bucket de 5/min mesmo se o cliente enviar `X-Forwarded-For` falso rotativo.

**Why this priority**: o bucket atual usa o primeiro entry do XFF (controlado pelo cliente), então o limite FR-020 de login é inócuo atrás de qualquer proxy que anexe XFF.

**Independent Test**: teste HTTP `oneshot` no middleware —peer fixo, hops=0, XFF rotacionado a cada request: o 6º request de login recebe 429.

**Acceptance Scenarios**:

1. **Given** hops=0 e peer P, **When** 6 requests a `/auth/password/login` com XFF diferentes, **Then** os 5 primeiros passam e o 6º é 429.
2. **Given** hops=1 e XFF `falso, real`, **When** o middleware resolve o IP, **Then** usa `real` (entry anexado pelo proxy) e ignora `falso`.
3. **Given** hops=2 e XFF `falso, real, proxy`, **When** resolve, **Then** usa `real`.
4. **Given** hops=2 e XFF com 1 entry só, **When** resolve, **Then** nenhum header é confiável: usa o peer.

### User Story 2 - Refresh não aceita bucket por header não autenticado (Priority: P2)

Como operadora, quero que `x-user-id` forjado não crie bucket próprio no endpoint de refresh.

**Acceptance Scenarios**:

1. **Given** requests de refresh do mesmo IP com `x-user-id` diferentes, **When** excedem 20/min, **Then** recebem 429 pelo bucket do IP.

### Edge Cases

- XFF com entries inválidos (não-IP) são filtrados antes da indexação.
- Múltiplos headers `x-forwarded-for` são concatenados na ordem recebida.
- Sem peer (`ConnectInfo` ausente) e sem header confiável: fallback loopback (comportamento atual preservado).
- Cadeia menor que hops: header ignorado (fail-closed para o peer).

## Requirements

### Functional Requirements

- **FR-001**: `AppConfig` MUST ter `trusted_proxy_hops: u8`, default `0`, via `FLORA_APP__TRUSTED_PROXY_HOPS`.
- **FR-002**: `validate()` MUST rejeitar hops > 8 (cadeias confiáveis maiores não são suportadas).
- **FR-003**: Com hops=0 o resolvedor MUST ignorar `x-forwarded-for`/`x-real-ip` e usar o peer TCP, ou loopback na ausência dele.
- **FR-004**: Com hops≥1 o resolvedor MUST usar o entry `entries[len - hops]` considerando apenas a janela dos últimos `hops` entries brutos (todos devem parsear; senão peer). `x-real-ip` MUST ser usado somente quando `x-forwarded-for` está totalmente ausente; depois peer/loopback.
- **FR-005**: O bucket de refresh MUST ser por IP resolvido; `x-user-id` não é mais insumo do limiter.
- **FR-006**: O `POST /bootstrap` MUST registrar `session.ip_address` com a mesma resolução (sem peer conhecido: `None` quando nada é confiável).
- **FR-007**: O servidor MUST injetar `ConnectInfo<SocketAddr>` (`into_make_service_with_connect_info`).
- **FR-008**: `.env.example` e `AGENTS.md` MUST documentar o default fail-closed e o valor 1 para o Seed atrás do Coolify.

### Non-goals

Binding por usuário autenticado no refresh (exige sessão no middleware), backend Valkey, mudanças de schema ou de floors de contratos DB.

## Success Criteria

- **SC-001**: XFF rotacionado com hops=0 não muda o bucket (teste HTTP 429 na 6ª tentativa).
- **SC-002**: hops=1 ignora entries à esquerda do entry anexado pelo proxy (unit).
- **SC-003**: Gates locais e CI remota verdes no head exato do PR (ver roadmap).
