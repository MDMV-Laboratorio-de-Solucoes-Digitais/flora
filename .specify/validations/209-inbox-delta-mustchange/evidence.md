# Evidence — 209 INBOX delta + must_change_password (spec 191)

- Base: `github/dev@065b53f20`; branch `feat/209-must-change-password`; data: 2026-12-11.

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 0 | Delta de INBOX desde a triagem 208 (`find -newer` na memória da Autonoma + `git ls-tree` no flora) | único item novo: `INBOX-soberania-cloudflare-config-2026-12-11.md` (+ nosso próprio arquivo de triagem do 208) | inventário |
| 0b | `curl www/apex mdmv.com.br/calculadora/` | 308 www→apex; apex **404** — sintoma reproduzido [EV]; dono = Autonoma/SWE (credencial Cloudflare, Tier 4); recibo escrito em `Soberania Digital/.specify/memory/INBOX-flora-triagem208-soberania-cloudflare-2026-12-11.md` + adendo na delegação 208 | PASS (delegado) |
| 1 | Leg `contract::auth::db_` em PG18 fresco | **30 passed / 0 failed** (incl. novo `db_password_change_clears_must_change_flag`) | PASS |
| 2 | Leg `contract::rbac::db::db_` | **7 passed / 0 failed** | PASS |
| 3 | `cargo fmt --check`; clippy `-D warnings`; `check_gate_integrity.py` | PASS; PASS (exit 0); PASS — `all 15 db contract floors intact (160 total)` | PASS |
| 4 | Sondas prod/staging (herdadas da abertura/triagem 208, mesmo dia) | `ok=true` 7/7 nos dois ambientes | PASS |
| 5 | CI remoto + ACR no PR | [NV] até o PR | PENDING |

Incidente de implementação registrado: a primeira rodada do leg auth falhou em massa com `column must_change_password is of type boolean but expression is of type text` — os INSERTs ganharam a coluna no meio da lista mas o bind ficou no fim; corrigida a ordem dos binds (coluna é o $6), leg verde. Nenhuma outra suíte foi afetada (rbac 7/7 na sequência).

## Round 1 ACR (INCORRECT) → correção

- **HIGH:** `WILDCARD_ADMIN_SQL` (`bootstrap_recovery.rs`) decodificava `User` sem a coluna nova — único `query_as::<_, User>` fora do repositório não atualizado (varredura completa pós-fix: 12 sites, todos com a coluna). Corrigido com `u.must_change_password` na lista; leg `bootstrap` 13/13 verde e clippy exit 0 reexecutados. O caminho segue gated pela expiração ADR-0007 nos callers, mas a função pública não fica quebrada por construção.
- Segurança do endpoint, honestidade das disposições e recibos externos confirmados pela ACR sem blockers.
