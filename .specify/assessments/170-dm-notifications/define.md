# Define - 170

## Requisitos funcionais

- **FR-001**: ao enviar uma DM, o destinatário MUST receber uma notificação in-app `DirectMessage` com `target_url = /dms`, escopada à org da conversa.
- **FR-002**: a notificação MUST ser deduplicada por conversa enquanto não lida (no máximo uma por par/conversa), sem nunca bloquear o envio da mensagem.
- **FR-003**: o autor MUST NOT receber notificação da própria mensagem.
- **FR-004**: a central MUST rotular o tipo em pt-BR e resolver `/dms` como destino seguro.
- **FR-005**: o CHECK de `event_type` no banco MUST aceitar `DirectMessage` sem remover os tipos existentes.

## Não-objetivos

Push/e-mail, notificação em tempo real dedicada, preferências de silenciamento, notificação por anexo.

## Critérios de sucesso

- **SC-001**: `cargo fmt`/`clippy`/`test --workspace` verdes.
- **SC-002**: contrato DB novo (criação, dedup, autor, leitura) verde em PG18.
- **SC-003**: frontend `check`/`lint`/unit verdes.
- **SC-004**: gate autoritativo PASS com piso `dms` 22 → 23 (124).
