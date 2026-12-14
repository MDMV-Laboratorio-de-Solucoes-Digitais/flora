# Converge 227 — agregadores CI (B3) (append-only)

- Desenho fiel à spec: agregadores por workflow com lógica só via env (sem `if:` de step, respeitando o contrato dos canários); workers byte-idênticos.
- Correção pós-ACR r1 (INCORRECT: 1 high + 1 medium + 1 low):
  - **Switch refeito em Python testável** (`scripts/ci/branch_protection_switch.py`): o payload PUT agora reconstrói escalares a partir do GET — booleanos via `.enabled`, users/teams/apps como login/slug, `required_signatures` omitido (não é parâmetro do PUT), `lock_branch`/`lock_in_progress`/`allow_fork_syncing` incluídos, fail-closed sem `required_status_checks` válido. Preflight: monta e valida os payloads dos **dois** branches antes de qualquer PUT; apply verifica ambos depois. Workflow ganha checkout e delega ao script.
  - **Pinos de agregador** no oráculo e nos canários: `needs` exato + needles do shell (`FRONTEND_BUILD_RESULT`, `RUST_BUILD_RESULT`, `DB_TESTS_RESULT`, `DEPENDENCY_REVIEW_RESULT`, `success|skipped) ;;`, `fail=1`, `exit "$fail"`/`exit 1`) — mutações de needs-drop, exit-0 e case permissivo detectadas no self-test (3 casos novos 227).
  - Prova local do switch com `gh` fake: dry-run imprime payloads tipados; apply captura PUTs com `enforce_admins: bool`, contexts `[ci-gate, rust-gate]`, users `["alice"]`, sem `required_signatures`.
- Pendente: CI remoto no head exato (agregadores como canário no próprio PR) + ACR r2; janela de proteção é passo posterior separado (dry-run dispatchado e arquivado na evidência).
- Resíduo da ACR r2 (médio): needles por nome de variável eram satisfeitos pelas linhas de env. Fortalecidas para as condições exatas (`"$RUST_BUILD_RESULT" != "success"` etc.) nos dois validadores; mutação local `!=`→`=` agora é detectada por ambos (provado e restaurado).
