# Spec 224 — hub realtime multi-nó via relay Valkey com tag de origem

Assessment: `.specify/assessments/224-multi-node-hub/` (decision `Verdict: go`, Option 2).

## Objetivo
Eventos originados em qualquer réplica da API chegam aos sockets de todas as réplicas que compartilham o mesmo Valkey — sem tocar nenhum call site de publish, sem duplicar por eco de relay, e com comportamento mono-nó inalterado quando o messaging está desligado.

## Requisitos
- FR-001: `HubEnvelope` serializável (Serialize/Deserialize em envelope, target e evento) com campo novo `origin: Uuid` = id do processo (`node_id()` via OnceLock, gerado uma vez); construtores existentes preenchem origin automaticamente. Predicados puros: `originates_here(env)` (origin == node_id) e `originates_elsewhere(env)` (origin != node_id).
- FR-002: `flora-messaging` ganha publish/subscribe do tópico de hub `flora:hub:v1`: `publish_hub(payload_json)` e `subscribe_hub() -> mpsc::Receiver<String>` (pump task interna sobre o pubsub; serviço construído sem Client retorna erro em subscribe). O publish legado de `Message` por canal permanece como está.
- FR-003: `AppState::new`, quando `messaging_service` existe, sobe duas tarefas relay destacadas (vida útil do processo, handles descartados intencionalmente): (out) receiver extra do hub local → serializa → `publish_hub`, apenas envelopes `originates_here`; (in) subscribe com reconexão simples (sleep 5s entre tentativas) → desserializa (falha = warn+skip) → publica no hub local apenas `originates_elsewhere`. Lag no receiver do relay-out é warn+continue (best-effort documentado).
- FR-004: presença relayada como os demais eventos (best-effort); contadores de presença seguem per-node (documentado no código). Nenhum call site de publish muda.
- FR-005: testes — unit: round-trip serde do envelope (NewMessage e PresenceChanged) + predicados de origem; integração ignorada em flora-messaging (`FLORA_TEST_VALKEY_URL`): publish A → subscribe B recebe o payload. Sem Valkey no ambiente, relay não sobe e nada muda (degradação atual).

## Critérios de aceite
- Teste ignorado verde contra Valkey real descartável local (evidência registrada).
- Workspace clippy/test verdes; leg websocket DB 13/13; frontend intocado; oráculo 170 (nenhum piso novo — teste ignorado fora das legs de contrato).

## Não-objetivos
Presença autoritativa; ordenação global/dedup além do guarda de origem; remover o publish legado de `Message`; tópicos por org; UI.

## Preservado (declarado)
Entrega local sem messaging byte-idêntica; ResyncRequired (223) cobre perdas residuais do relay best-effort; isolamento por org no forward inalterado.
