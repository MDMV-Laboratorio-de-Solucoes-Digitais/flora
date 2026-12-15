# Fix — WARN nos ramos silenciosos de claims (2026-12-15)

## Mudança (um arquivo)

Arquivo: `flora-api/src/oidc.rs` — quatro `tracing::warn!` adicionados
imediatamente antes dos retornos de erro correspondentes:

- `id_token nonce mismatch` (sem valores);
- `id_token missing sub` (sem valores);
- `id_token email is not verified` com `email_verified = ?Option<bool>`
  (booleano, não PII);
- `id_token missing email claim` no `ok_or_else` da extração (sem valores).

## Fora de escopo

- Nenhuma regra de aceitação muda nesta entrega: ela só torna a próxima
  tentativa em staging auto-diagnosticável pelo log.
