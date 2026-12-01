# Validação R4 — ciclo 141: Gestão de mensagens do próprio autor e autoria escopada à organização

- **Status**: PASS local; `[NV]` CI remoto no head do PR, ACR pós-push e promoção `dev -> main`.
- **Comportamento final**: autoria de mensagem escopada por membership da organização dentro da `TenantTx` (`sender_name`/`sender_avatar_url` nulos para `sender_id` cross-org legado, `sender_id` preservado) e UI `/channels` com edição inline e exclusão pelo próprio autor, selo "editada", foco devolvido e regiões vivas; outros autores sem controles.
- **Evidência**: `.specify/validations/141-chat-ownership/evidence.md` (tabela comando → saída), `captures/03b-chat-edited.png` e `captures/03c-chat-deleted.png`, `test-roadmap.md`.
- **Gates**: `cargo fmt --check`/`clippy -D warnings`/`deny` RC 0; `cargo test -p flora-core -p flora-api -p flora-tests` 93 passed / 96 ignored; contrato `contract::messaging::db_` **6 passed**; `check_gate_integrity.py` PASS (11 legs / 96); `check_deploy_workflows.py` + `--self-test` PASS; frontend `check` 0/0, `lint` limpo, Vitest `server` 25 arquivos / **111 testes**, `build` ok; sonda focada em navegador real **8/8** com capturas e `WCAG 2.2 AA em /channels: sem achados`.

## Agentic Code Review

- **Rodada 1** (`ACR141ChatOwnership`, contexto/provider independente) — `Verdict: correct`; sem blockers. Lacunas de requisito: P2 sem região viva de sucesso; P3 selo ausente em respostas de thread. Ambos corrigidos, junto de duas asserções de teste reforçadas.
- **Rodada 2** (`ACR141Round2`) — `Verdict: correct`; sem blockers. Confirmou a região viva (`role="status"` + `aria-live="polite"`, uma por atualização, sem acúmulo), o selo em respostas, a coerência das fixtures/E2E e a validade dos seletores.
- **Advisories remanescentes (não bloqueantes, dono = próximo ciclo)**:
  1. Contrato cobre POST/list/`?after=`; o payload enriquecido de `PATCH`/`DELETE` para `sender_id` sem membership (sessão antiga após remoção de membership) não tem asserção dedicada.
  2. `saveEdit` trata rascunho vazio/inalterado como cancelamento silencioso (decisão de UX registrada em `clarify.md`).
  3. A suíte E2E completa fica instável sob contenção de host por `test.setTimeout(180_000)` interno; o roteiro deste ciclo é coberto pela sonda focada determinística.

## Rollback

Reverter o merge do PR; sem migrations, sem dados alterados, sem dependências novas.
