# Concept — 135: Gerador de Senhas Fortes e Provisionamento Local

## Solução Proposta
1. **Gerador CSPRNG client-side (`passwordGenerator.ts`):**
   - `crypto.getRandomValues` com *rejection sampling* em nível de byte (`byte < 248` para alfabeto de 62 caracteres) e *rejection sampling* de candidato inteiro garantindo presença das 4 classes.
   - Formato `xxxxxx-xxxxxx-xxxxxx-xxxxxx` (27 chars, ~142,9 bits), alfabeto sem homóglifos (`0O1lI`) e com símbolos seguros (`!@%+=`), validado por `validateFloraPassword`.
2. **Componente `PasswordGeneratorField.svelte` (Svelte 5 Runes + `@lucide/svelte`):**
   - Botões **Gerar senha forte**, **Copiar senha** (com fallback `.select()`) e **Mostrar/Ocultar**.
   - Auto-revelação (`type="text"`) após clique em Gerar; `role="status"` `aria-live="polite"` sem jamais expor a senha no anúncio.
   - Dois modos: `mode="self"` (`autocomplete="new-password"` no Bootstrap dentro de `<form>` semântico) e `mode="admin-provision"` (`autocomplete="off"` + `data-1p-ignore`/`data-bwignore`/`data-lpignore` em `MemberManager.svelte`).
3. **Provisionamento atômico em `POST /api/v1/roles/members`:**
   - `AddMemberRequest` aceita `display_name: Option<String>` e `password: Option<String>` (com `Debug` redigindo a senha).
   - Quando `password` é informado: executa em `TenantTx`, rejeita `409 Conflict` se o e-mail já existir em `users` (anti-takeover), valida e faz hash Argon2id via `PasswordService::hash` (mapeando `field: "password"` em `422`), cria `User` ativo + `Membership` atomicamente.
