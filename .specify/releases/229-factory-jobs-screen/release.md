# Release — 229-factory-jobs-screen

- **Slug:** `229-factory-jobs-screen`
- **SemVer (documental):** MINOR — nova tela read-only `(app)/factory`, rota server-side
  `GET /api/factory-jobs` e componentes de checklist/mídia; sem bump de versão neste PR.
- **Changelog (FR → entrega):**
  - `feat(factory)`: **FR-001/002/003/011** — proxy SvelteKit same-origin valida sessão com
    `/api/v1/roles/me`, exige `org:admin`/`*`, chama `GET /factory/jobs` com token de serviço
    server-side, timeout e erros 401/403/502/503/504 sanitizados (sem `last_error`/nota/token).
  - `feat(factory)`: **FR-004/005** — tipos/parser `factory-jobs/1`, quatro filas com contagem,
    ordenação risco→idade→id, labels explícitos de desconhecido/stale.
  - `feat(factory)`: **FR-006** — `ApprovalChecklist` com `pass|fail|unknown|na`, âncora e linha
    exata `N/A — sem superfície de usuário`; item só apto com checklist presente e todos pass/na.
  - `feat(factory)`: **FR-007/009** — tabela (padrão) e quadro com WIP, filtros/visão/página/item
    persistidos na URL; estados loading, erro com retry, vazio e filtro-vazio distintos.
  - `feat(factory)`: **FR-008/010** — `MediaPreview` em diálogo não modal acessível (hover/foco/
    toque, Escape, foco de retorno, alt/legenda); tabela semântica e axe WCAG 2.2 AA light/dark.
  - `feat(factory)`: **FR-012/013** — testes determinísticos com fixtures `ok/stale/error`,
    relógio de `generated_at`, zero import cross-repo; E2E/axe e capturas reais.
  - `docs(i18n/nav/ops)`: chaves pt-BR, entrada condicional na sidebar e variáveis server-side
    documentadas em `.env.example` e `docs/research/factory-jobs-authz.md`.
- **Fora do escopo:** escrita/aprovação, DAG/timeline, SSE/WebSocket, multiusuário amplo,
  mudanças no hub/`autonoma-plugin`, deploy e merge em `main`.
- **Rollback:** reverter o merge do PR; rota/página/componentes são aditivos, sem migração,
  schema ou dado persistido. Remover `FLORA_FACTORY__HUB_URL/TOKEN` do ambiente desabilita a
  rota com 503 fail-closed; a sidebar some para não-admin.
- **Comunicação:** PR body com kit visual MDMV e screenshots reais (`screenshots/`), roteiro e
  evidência; nota append-only em `converge.md` e `STATE.md`/ROADMAP conforme o ciclo.
