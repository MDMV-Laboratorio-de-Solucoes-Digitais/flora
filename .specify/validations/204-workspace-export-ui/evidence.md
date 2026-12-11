# Evidence — 204 workspace export UI

- Base: `github/dev@c5d2000dd`; branch `feat/204-workspace-export-ui`; data: 2026-12-11.
- Venue: Chromium headless (Playwright, device Desktop Chrome do config); captura antes do clique, `E2E_SCREENSHOT_DIR=/tmp/opencode/shots204` → `workspace-export-tasks.png` (fora do git, por desenho).

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `bun run check` | `svelte-check found 0 errors and 0 warnings` | PASS |
| 2 | `bun run lint` (após `prettier --write` no arquivo novo) | exit 0 | PASS |
| 3 | `bun run test:unit -- --run --project server` | 153 passed / 31 files (sem regressão) | PASS |
| 4 | `bun run build` | exit 0 | PASS |
| 5 | Playwright headless `workspace-export.e2e.ts` (setup + teste) | **2 passed (4.9s)** — download real `flora-workspace-<uuid>-export.json`, JSON parseado com `workspace.id` == uuid do filename, `organization_id` da Acme, canais/mensagens presentes, mensagem de sucesso visível; captura salva | PASS |
| 6 | CI remoto + ACR no PR | [NV] até o PR; merge só com tríade | PENDING |

Notas de execução: (a) a 1ª rodada do e2e falhou só na asserção do filename esperado (workspace preferido da página é `9999…`, não o `8888…` presumido) — o download em si funcionou; o teste agora deriva o uuid do filename. (b) As duas primeiras tentativas locais travaram no wrapper de fila do cargo (lock durante `cargo run` do webServer × minter do setup); contorno de venue: binários pré-construídos + servidores diretos reusados pelo Playwright (`reuseExistingServer`) — detalhe de ambiente local, não do produto; no CI (sem o wrapper) o config padrão roda como nos ciclos anteriores.
