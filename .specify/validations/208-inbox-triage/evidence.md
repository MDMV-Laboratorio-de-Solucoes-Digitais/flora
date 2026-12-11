# Evidence — 208 INBOX triage + MWG color-scheme sync

- Base: `github/dev@b71a1006f`; branch `feat/208-inbox-triage`; data: 2026-12-11.

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `check_endpoints.py` produção | `ok=true`, probes 200×7 (2026-12-11) | PASS |
| 1 | `check_endpoints.py` staging | `ok=true`, probes 200×7 | PASS |
| 2a | `legacy-scan` baseline (pinado, telemetria off) | **1 finding** `dark-mode-toggle` em `src/app.html:33` (toggle sem sincronizar o meta) | baseline |
| fix | script inline + `theme.ts` sincronizam `meta[name="color-scheme"]` | diff mínimo (app.html + theme.ts) | — |
| 2b | `legacy-scan` pós-fix | **0 findings** (155 arquivos escaneados) | PASS |
| 3 | `bun run check` | `0 errors and 0 warnings` | PASS |
| 3 | `bun run lint` | limpo (prettier+eslint) | PASS |
| 3 | `test:unit` server | 153 passed (31 arquivos) | PASS |
| 3 | `test:unit` client | 15 passed (2 arquivos) | PASS |
| 3 | `bun run build` | exit 0 | PASS |
| 4 | CI remoto + ACR no PR | [NV] até o PR | PENDING |

Triagem (resumo; detalhe nas disposições anexadas a cada INBOX e na delegação consolidada `INBOX-flora-triagem-208-2026-12-11.md` na Autonoma): MWG resolvido exceto re-scan (feito); repaginação executada exceto agregador Tier 4 (delegado); correções interagentes resolvidas (D15/D11/ADR-0008); lado Autonoma — 7 INBOX encerrados por superação/evidência (deploy web, incidentes de DB ×2, mirror+DMs, bootstrap-env, seeds/staging), 2 reafirmados ao dono (RT-004b Autonoma; Tier 4s), `must_change_password` registrado como candidato do próximo ciclo com assess próprio. Mirror Forgejo hoje sincronizado (`ls-remote origin` == GitHub em dev/main) [EV].

## Nota — falha de deploy staging observada (2026-12-11)

- Run `48780321140` ("Build & Deploy Flora Web — Staging", disparada pelo merge #792 às 12:13:22Z) concluiu **failure** no step de push ao GHCR: build da imagem web `linux/arm64` verde (vite build ok, layers exportadas), falha `ERROR: unknown blob` ao enviar uma layer — falha transitória de registro/buildx **depois** do build verde, em workflow advisory de deploy (não é check required). Runs anteriores do mesmo workflow: success (11:33Z, 11:27Z, 10:51Z). As sondas de staging desta triagem retornaram `ok=true` (imagem anterior íntegra servindo). Classificação: [EV] transitório de registry; o backup manual `workflow_dispatch -f deploy=true` existe para re-disparo pelo SWE se quiser a imagem nova em staging já. Não bloqueia este PR (nenhum required check envolvido).
