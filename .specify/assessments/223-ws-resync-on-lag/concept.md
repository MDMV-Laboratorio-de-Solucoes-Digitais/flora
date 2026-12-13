# Shape — 223 WS resync on lag

## Option 1 — Não fazer nada (warn no log)
Appetite: `small` (zero). Lacuna silenciosa permanece. Rejeitada: o conserto é uma variante + um case sobre infra existente.

## Option 2 — Sinal ResyncRequired no Lagged + catch-up no cliente (recommended)
Servidor: variante nova `WsServerMessage::ResyncRequired{sipped}` enviada ao socket que lagou (best-effort; falha de envio encerra o loop como hoje). Cliente: case que executa o mesmo catch-up do handler de `open` — extrair helper `runCatchup()` usado pelos dois gatilhos (canal ativo + listeners DM × assinaturas). Testes: unit Rust da serialização + unit TS do dispatch; leg websocket como regressão. Appetite: `small`.
- Trade-offs: o resync é por-socket e conservador (refaz snapshot/cursor mesmo se o gap era de outro canal) — idempotente pelos upserts existentes.
- Rabbit holes: tempestade de resyncs se o hub lagar repetidamente — mitigado por ser 1 aviso por episódio de lag (o `recv` subsequente sai do estado Lagged).
- O que derruba: se o cliente antigo quebrar com tipo desconhecido — o switch atual tem default seguro (verificar no unit).

**Recommended option:** Option 2 — aviso de resync no Lagged disparando o catch-up existente.

## Option 3 — Replay in-band (servidor retém e reenvia perdidos)
Appetite: `medium`. Retenção de envelopes por socket/org + protocolo de ack — estado novo para um caso raro, duplicando o catch-up REST já provado. Rejeitada.

## Fora do shape (Out of scope da recomendada)
Hub multi-nó/Valkey subscribe; replay in-band; presença distribuída; mudar capacidade/cursor; novos eventos de domínio.

## Assumptions to Validate
- A1: cliente antigo ignora tipo desconhecido sem erro (switch default) — unit test cobre.
- A2: `skipped` do tokio é `u64` serializável direto no payload.
