# Feature Specification: Métricas reais no /metrics

**Feature Branch**: `feature/163-real-metrics`
**Created**: 2026-12-06
**Status**: Draft
**Input**: Subir o `/metrics` de stub estático para contadores agregados reais (gap `ROADMAP.md:424`), sem crate nova e sem labels de alta cardinalidade.

## User Scenarios & Testing

### User Story 1 - Operador vê contadores reais de HTTP (Priority: P1)

Como operador de uma instalação Seed em VPS única, quero `curl` no `/metrics` e ver requests por método/classe de status, latência agregada e estado do pool, para diagnosticar carga e erros sem implantar um coletor.

**Why this priority**: hoje o endpoint mente por omissão — emite só `flora_api_up 1` e não permite distinguir "sem tráfego" de "coletor quebrado".

**Independent Test**: `oneshot` no middleware (POST /login 200 ×2, GET rota inexistente 404, GET /health e /metrics excluídos) e inspeção dos contadores; `render()` unitário para formato.

**Acceptance Scenarios**:

1. **Given** estado zerado, **When** `render()` é chamado, **Then** as duas linhas legadas estão presentes e todas as séries novas aparecem zeradas.
2. **Given** 2 POST 200 e 1 GET 404 observados, **When** renderiza, **Then** `flora_http_requests_total{method="post",status_class="2xx"} 2` e `{method="get",status_class="4xx"} 1`.
3. **Given** requests a `/metrics` e `/health*`, **When** contam tráfego, **Then** essas rotas são excluídas dos contadores.

### Edge Cases

- Restart do processo zera contadores (semântica aceita; `flora_process_uptime_seconds` torna o reset visível e `rate()` de Prometheus trata resets).
- Método fora de GET/POST/PUT/PATCH/DELETE cai na classe `other`; status fora de 2xx–5xx idem.
- Handler que entra em pânico não pode vazar o gauge in-flight (guard com Drop).
- Sem pool acessível no teste (pool lazy desconectado): gauges reportam os valores síncronos do sqlx (`size()`/`num_idle()`), sem query.

## Requirements

### Functional Requirements

- **FR-001**: O sistema MUST manter contadores em memória (`AtomicU64`), método (6 classes) × classe de status (2xx/3xx/4xx/5xx/other), sem labels de rota/workspace/org/IP.
- **FR-002**: O sistema MUST observar a duração de cada request contado em histograma agregado (`le` 0.05/0.1/0.3/1/2.5 + sum/count), sem label de rota.
- **FR-003**: `/metrics` MUST seguir emitindo `flora_api_up 1` e `flora_api_info{service="flora-api"} 1` e o mesmo Content-Type.
- **FR-004**: O `/metrics` MUST emitir gauges de pool (`size`, `idle`, `active=size−idle`), capabilities (search/messaging 0|1) e uptime em segundos.
- **FR-005**: O middleware MUST excluir `/metrics` e `/health*` e MUST observar o status final (inclusive 429 do rate limiter).
- **FR-006**: O gauge in-flight MUST voltar a zero ao fim de cada request, inclusive em unwind por pânico (guard Drop).
- **FR-007**: ADR-0001 MUST ganhar emenda datada registrando a troca de "static" para contadores reais agregados; `ROADMAP.md` e `OBJETIVO.md` MUST refletir o novo estado (OTLP continua diferido).

### Non-goals

Labels por rota, crate `prometheus`/`metrics`, OTLP/exporter, autenticação do endpoint, RSS, gauge de presença WebSocket.

## Success Criteria

- **SC-001**: Após tráfego roteado, os contadores renderizados refletem fielmente a mistura (teste oneshot).
- **SC-002**: Consumers atuais intactos: `check_endpoints.py` segue 200-only e passa; teste legado das duas linhas continua válido via `render()`.
- **SC-003**: Gates locais e CI remota verdes no head exato do PR.
