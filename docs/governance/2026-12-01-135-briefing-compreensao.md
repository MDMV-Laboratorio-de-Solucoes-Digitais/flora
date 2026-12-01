# Briefing de Compreensão — Ciclo 135: Gerador CSPRNG de Senhas Fortes e Provisionamento Local

- **Data:** 2026-12-01
- **Spec / Ciclo:** `135-password-generator` · **Issues:** `#462`, `#463`, `#464`, `#465`

## 1. O que mudou e por quê
1. **Gerador CSPRNG (`apps/frontend/src/lib/utils/passwordGenerator.ts`):** Usa `crypto.getRandomValues` com *rejection sampling* em nível de byte (`byte < 248` para alfabeto de 62 símbolos) e *rejection sampling* de candidato inteiro para garantir simultaneamente maiúscula, minúscula, dígito e símbolo seguro (`!@%+=`), sem homóglifos (`0O1lI`) e sem `$`/aspas/barras, no formato `xxxxxx-xxxxxx-xxxxxx-xxxxxx` (~142,9 bits).
2. **Componente `PasswordGeneratorField.svelte`:** Interface única reutilizada no *First Seed Bootstrap* (`mode="self"`, `autocomplete="new-password"` dentro de `<form>` semântico) e na criação de membros em `/settings` (`mode="admin-provision"`, `autocomplete="off"` + `data-1p-ignore`/`data-bwignore`/`data-lpignore`), com auto-revelação ao gerar, cópia com fallback `.select()` e `role="status"` sem vazar o segredo.
3. **Provisionamento atômico em `POST /api/v1/roles/members` (`flora-api/src/routes/rbac.rs`):** Quando `password` é informado, valida via `PasswordService::validate_password(raw_password, "password")` (`422`), gera hash Argon2id, verifica existência prévia do e-mail em `TenantTx` (rejeitando `409 Conflict` para impedir *account takeover*), cria `User` ativo e `Membership` atomicamente e redige `password` na implementação manual de `std::fmt::Debug`.

## 2. Fronteiras explícitas
- Sem alterações de schema/migrations; compatibilidade total com chamadas legadas sem `password`.
- Nenhum segredo em logs ou URLs; nenhuma captura PNG versionada no Git (evidências hospedadas em Gist público).
