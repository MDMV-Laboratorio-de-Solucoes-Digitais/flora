# Evidence — Frontend latest stable + imagem Docker enxuta

**Data:** 2026-12-28 · **Worktree:** `.specify/queue/worktrees/frontend-deps-latest` ·
**Branch:** `chore/deps-latest-stable` · **Base:** `origin/dev@71604332d` ·
**Código commitado:** `50a8cda53` (48 commits, um arquivo por commit).

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `npm audit --json` e `--omit=dev` | `{info:0,low:0,moderate:0,high:0,critical:0,total:0}` | PASS |
| 2 | `npm ci` | `added 277 packages`, 0 vulnerabilities | PASS |
| 3 | `bun install --frozen-lockfile` | `Checked 288 installs across 327 packages (no changes)` | PASS |
| 4 | comparar versões dos locks | `diff count 0` | PASS |
| 5 | `bun run check` | `svelte-check found 0 errors and 1 warning in 1 file` | PASS |
| 6 | `bun run lint` | prettier `All matched files use Prettier code style!`; eslint sem erros | PASS |
| 7 | `bun run test:unit -- --run --project server` | `34 passed (34)` / `176 passed (176)` | PASS |
| 8 | `bun run test:unit -- --run --project client` | `6 passed (6)` / `41 passed (41)` | PASS |
| 9 | `bun run build` | adapter-node `✔ done` | PASS |
| 10-11 | Docker build (`deps-v2`) + inspeção + smoke | `exit=0`; `npm/npx/corepack/yarn/opt_yarn=removed`; `vite/ws/tar/cross-spawn/brace-expansion/eslint/vitest/typescript-eslint=absent`; `pkg_count=14`; `/bin/tar` busybox permanece; `http=200`; `Listening on http://0.0.0.0:3000` | PASS |
| 12 | `cargo check --workspace --all-targets --locked` | `Finished dev profile ... in 6m 53s` | PASS |
| 12b | `cargo vet --locked --no-minimize-exemptions` | `Vetting Succeeded (430 exempted)` após atualizar isenções de sqlx/tokio/libredox/objc2 | PASS |
| 13 | scripts CI | `ci-path-policy: PASS`, `ci-canaries: PASS`, `gate-integrity: PASS`, `deploy-workflows: PASS` | PASS |
| 14 | CI remoto no head do PR | `[NV]` até observação ao vivo no GitHub Actions; atualizar após abrir o PR | NV |

Captura: `.specify/validations/frontend-deps-latest/screenshots/login.png` (`Entrar · Flora`,
`http://127.0.0.1:4174/login`, 1400×900, headless Chromium, servidor adapter-node do build).
Sem mudança de UI/UX; a captura é evidência de runtime real.
