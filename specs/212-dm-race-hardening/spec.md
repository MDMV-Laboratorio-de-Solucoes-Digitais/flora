# Spec 212 — DM race hardening

## Objetivo
Fechar as corridas entre catch-up, load-older e handlers de tempo real na página de DMs, com exclusão mútua e drenagem completa de buffers.

## Requisitos
- FR-001: `catchUpConversation` chamado durante load-older **não** executa concorrentemente (não limpa buffers, não substitui a lista); fica **adiado** para a conversa visível e é re-disparado uma vez pelo término do load-older em voo.
- FR-002: Updates/deletes que chegam durante o `await tick()` do load-older são drenados sincronicamente antes do término (apply + clear), sem janela para interleave posterior.
- FR-003: Drenagem de buffers no load-older ressincroniza o preview da conversa na lista (última mensagem restante), como já fazem load inicial e catch-up.
- FR-004: Erro no load-older compensa o scroll pelo delta de altura do banner inserido (leitura do usuário não salta).
- FR-005: Comportamento preservado nos fluxos sem concorrência (load inicial, load-older limpo, catch-up isolado, envio, incoming): nenhuma mudança observável.

## Não-objetivos
Serialização genérica de requests; mudanças em `dmMessages.ts`/API; typing/reaction.
