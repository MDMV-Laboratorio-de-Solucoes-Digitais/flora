# Security Checklist — 135-password-generator

- [x] Sem `Math.random()` nem viés de módulo (`byte < 248` para alfabeto 62).
- [x] `Debug` de `AddMemberRequest` redige `password` (`[REDACTED]`).
- [x] `role="status"` / `aria-live="polite"` nunca interpola o valor da senha.
- [x] Bloqueio anti-takeover `409 Conflict` se `email` já existir em `users` quando `password` for enviado.
- [x] Hash Argon2id via `PasswordService::hash` e transação `TenantTx` (`begin_tenant` + `reassert` + `commit`/`rollback`).
- [x] `mode="admin-provision"` usa `autocomplete="off"` e `data-1p-ignore`/`data-bwignore`/`data-lpignore`.
