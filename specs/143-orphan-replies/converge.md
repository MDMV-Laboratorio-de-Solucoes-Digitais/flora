# Converge - 143: Respostas de thread visíveis após exclusão do pai (append-only)

- **2026-12-02**: `T001` implementado - `partitionThreadMessages` + integração no `ChatLayout` (raízes, mapa por pai, seção `#orphan-replies`) + chaves i18n. `T002`: 6 testes Vitest (`tests/unit/thread-messages.test.ts`) e sonda Playwright com 9/9 checks. `T003`: drift do ciclo 141 corrigido (`110 -> 111`, `#message-action-<id>`) e artefatos R4/R7.
- **Correção herdada do ACR de promoção (142)**: `<title>Flora</title>` movido para depois de `%sveltekit.head%` (título da landing passou a ser exposto); rollback de `release.md` aponta para revert/redeploy em `main`.
