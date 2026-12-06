# Intake - 162 trusted proxy hops

- **Ciclo**: 162 (NNN = maior prefixo em `specs/` + 2; 161 ocupado por intenção não especificada de outra sessão — branch local `feature/161-dm-list-presence-dot` sem commits/spec, preservada).
- **Problema**: `rate_limit_middleware` confia no primeiro `X-Forwarded-For` (e `x-user-id`) sem noção de proxy confiável. Atrás do proxy do Coolify, o primeiro entry é controlado pelo cliente: rotacionar XFF/X-User-Id gera bucket novo e nunca dispara o 429 de login/refresh/bootstrap.
- **Evidência**: `flora-api/src/middleware/rate_limit.rs:177-189` (primeiro entry), `:198-204` (`x-user-id`), `flora-api/src/routes/bootstrap.rs:139-152` (mesmo padrão); gap registrado em `ROADMAP.md:421`.
- **Consumidor**: operador do Seed atrás do Coolify e usuários legítimos dos endpoints de auth — nenhum artefato do ciclo.
