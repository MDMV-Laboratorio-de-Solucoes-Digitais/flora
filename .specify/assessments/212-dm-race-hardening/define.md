# Define — 212 DM race hardening

## Problema
Três corridas timing-dependent entre catch-up, load-older e handlers de tempo real na página de DMs (perda de update/delete bufferizado, lista atropelada, preview stale) + um cosmético (salto de scroll ao inserir banner de erro).

## Conceito
Exclusão mútua com deferimento: catch-up que chega durante load-older é **adiado** (flag por conversa) e re-disparado pelo `finally` do load-older; drenagem síncrona dos buffers **depois** do `tick()` (sem awaits entre drenar e `finally`, logo sem janela de interleave) com ressync do preview quando houve drenagem; compensação de scroll no caminho de erro do load-older. Fluxos normais byte-idênticos.
