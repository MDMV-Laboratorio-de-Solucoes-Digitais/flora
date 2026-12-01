# Evidência — 139 (2026-12-01, local; `[NV]` CI remoto até o PR)

| Passo | Comando/ação | Saída observada | Resultado | Captura |
|-------|--------------|-----------------|-----------|---------|
| 1–4 | fmt, clippy, deny, `cargo test --workspace` | exit 0 | PASS | — |
| 5 | `contract::tasks::db::db_` (PG18 `flora-139-pg18`) | `8 passed; 0 failed` (RED prévio: `expected 3 workspace tasks, got 1`) | PASS | — |
| 6 | `contract::notifications::db_` | `6 passed; 0 failed` | PASS | — |
| 7 | `check_gate_integrity.py` | PASS, 11 legs / 94 total | PASS | — |
| 8 | `bun run check` / `bun run lint` | 0 errors, 0 warnings / prettier+eslint exit 0 | PASS | — |
| 9 | `test:unit --project server` | 23 files / 100 tests passed | PASS | — |
| 10 | `bun run build` | exit 0 | PASS | — |
| 11 | Playwright Chromium | `4 passed (2.6m)`; WCAG 2.2 AA: sem achados em todas as 16+ auditorias | PASS | [board](https://gist.githubusercontent.com/lfgranja/ca424006af566aa6fd4790d5de69c0ae/raw/d20f832dd3a84d23e6b8b00ea4322f7b69505795/02-tasks-board.png) · [colaborativo](https://gist.githubusercontent.com/lfgranja/ca424006af566aa6fd4790d5de69c0ae/raw/5d714bf936e0a055e58a0c696b0c04559e8ab436/02b-tasks-collaborative-light.png) · [dark](https://gist.githubusercontent.com/lfgranja/ca424006af566aa6fd4790d5de69c0ae/raw/bed7a1747f80f7becc0e0dab6458fd4ddcaa6d14/17-tasks-dark-mode.png) |

Gist: https://gist.github.com/lfgranja/ca424006af566aa6fd4790d5de69c0ae (URLs verificadas com HTTP 200).

## Execuções do E2E e ajustes de ambiente

1. Execução 1: 500 no upload de arquivo. Causa: caminho de storage local não gravável. Correção de ambiente: `FLORA_STORAGE__LOCAL_PATH=/tmp/flora-139-storage`.
2. Execuções 2 e 3: 429 em `/api/v1/roles/members`. Causa: limitador geral em memória (100 req/min por IP, fixo em `flora-api/src/middleware/rate_limit.rs`) com o smoke inteiro vindo de um único IP (~126 requisições em ~75 s). Correção: uma única espera determinística de 61 s no teste, antes dos passos de settings/membros. O limitador não foi alterado.
3. Execução 4: `4 passed`.

## Oportunidades (backlog)

- `[INF]` Limitador configurável ou chaveado por usuário autenticado, para dispensar a espera do E2E.
- `[INF]` O limitador lê o IP de `x-real-ip`/`x-forwarded-for`; confirmar se esses headers são confiáveis atrás do proxy de produção. Não alterado neste ciclo.
