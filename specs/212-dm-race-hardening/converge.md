# Converge 212 — DM race hardening (append-only)

- Spec/plan/tasks/analyze convergidos sem desvio: o diff final (1 arquivo, +40/−1) é exatamente o desenho aprovado — guarda de deferimento no catch-up, drenagem pós-tick com ressync de preview, compensação de scroll no erro, re-disparo único no `finally`.
- Comportamento preservado declarado: fluxos sem concorrência (load inicial, load-older limpo, catch-up isolado, envio, incoming) byte-idênticos — suíte server 159 verde sem edição de asserts; helpers de merge/catch-up intocados.
- Pendente nesta data: CI remoto no head exato e ACR independente (tríade do PR). O restante do backlog técnico (prep SECURITY DEFINER p/ ADR-0006, auditoria persistida, cursor tupla) e os itens Tier 4 do pacote Seed (tag/release, flip RLS, envs de produção, corrida real de carga) seguem escalados.
