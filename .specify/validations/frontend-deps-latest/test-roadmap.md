# Test roadmap — Frontend latest stable + imagem Docker enxuta

**Escopo:** atualizar dependências do frontend para latest stable compatível, sincronizar
`package-lock.json`/`bun.lock`, validar o `Cargo.lock` herdado e remover devDependencies/npm
do runtime Docker — sem mudança funcional intencional de UI/API.

**Pré-condições:** worktree `.specify/queue/worktrees/frontend-deps-latest` no branch
`chore/deps-latest-stable`, base `origin/dev@71604332d`; Node 22+, Bun 1.4.4, Docker
BuildKit, Rust 1.98.1; `DISABLE_TELEMETRY=1 DO_NOT_TRACK=1`.

| # | Ação | Resultado esperado | Automatizável? | Superfície |
|---|---|---|---|---|
| 1 | `npm audit --json` e `npm audit --omit=dev --json` | 0 vulnerabilidades em ambos | Sim | CLI |
| 2 | `npm ci` | instalação limpa do `package-lock.json` (Docker) | Sim | CLI |
| 3 | `bun install --frozen-lockfile` | lock do Bun em sincronia com package.json | Sim | CLI |
| 4 | comparar versões npm vs Bun nos dois locks | 0 divergências | Sim | CLI |
| 5 | `bun run check` | 0 erros (warning `{@const}` legado documentado) | Sim | CLI |
| 6 | `bun run lint` | prettier + eslint PASS | Sim | CLI |
| 7 | `bun run test:unit -- --run --project server` | 34 arquivos / 176 testes PASS | Sim | Vitest server |
| 8 | `bun run test:unit -- --run --project client` | 6 arquivos / 41 testes PASS | Sim | Vitest browser |
| 9 | `bun run build` | adapter-node conclui | Sim | build |
| 10 | `DOCKER_BUILDKIT=1 docker build -t flora-web:security-test apps/frontend` | imagem construída | Sim | container |
| 11 | inspecionar runtime e smoke `/` | sem npm/yarn/vite/ws/eslint/vitest (node_modules/tar ausente; /bin/tar busybox permanece); HTTP 200; log `Listening on` | Sim | container |
| 12 | `cargo check --workspace --all-targets --locked` e `cargo vet --locked --no-minimize-exemptions` | exit 0; vetting succeeded | Sim | Cargo |
| 13 | scripts CI (`path_policy`, `canaries`, `gate_integrity`, `deploy_workflows`) | PASS | Sim | CLI |
| 14 | CI remoto no head exato do PR | `ci-gate` e `rust-gate` verdes | Sim | GitHub Actions |

**Capturas:** `.specify/validations/frontend-deps-latest/screenshots/login.png` — rota `/login`,
viewport 1400×900, `PORT=4174 node build/index.js` + Playwright headless, commit do branch.
Sem mudança visual/UX; a captura é evidência de build/servidor real, não par antes/depois.

**Rollback:** reverter os commits da branch (ou `git revert <merge>`); nenhuma migração,
schema, dado ou configuração de produção é alterada pelo PR.
