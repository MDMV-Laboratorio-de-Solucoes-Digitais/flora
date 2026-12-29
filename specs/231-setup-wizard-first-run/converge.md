# Converge — 231-setup-wizard-first-run (append-only)

## 2026-12-28 — implementação

- Assessment `setup-wizard-first-run` com `Verdict: go` condicional (6 Conditions) satisfeito por FR-001..FR-012.
- Backend: `GET /api/v1/bootstrap/discovery` read-only gateado no vazio (200/no-store; 410 depois) + builder puro com detecção de origem/host/forwarded, host_kind, sugestão de organização e 10 checks; sem segredos no payload.
- Frontend: `/(auth)/setup` (3 etapas: ambiente detectado → organização/admin → revisão/criar), redirect de `/login` e landing para `/setup` quando vazio, `/setup` → `/login` quando configurado; i18n pt-BR; e-mail/SMTP/CPaaS exibido como indisponível (Seed 0.1) com orientação de domínio/URL base/CORS.
- Testes: unit Rust do builder/parsers; 2 contratos DB `db_` (floor `bootstrap` 13→15); TS unit da lógica; spec browser do wizard/login; e2e+axe do `/setup`.
- Limites: MX/SPF/DKIM/DMARC, presets SMTP/CPaaS, teste SMTP e token de bootstrap ficam DEFER (triggers no decision); rótulos de proveniência e uso com leitor de tela real seguem `[NV]`.

## 2026-12-28 — validação local, correções e mídia

- Correções derivadas da verificação das capturas/e2e: (1) `search`/`realtime` passam a refletir capabilities reais do processo (`search_service`/`messaging_service`), não flags de config; (2) OIDC só é reportado `ok` com `issuer_url`+`client_id`+`client_secret` (o default `localhost:8080`/`flora@localhost` sem segredo deixa de ser falso "Tudo certo"); (3) etapa 3 troca `<dl>` aninhado por `<ul>` para zerar violações axe `definition-list`/`dlitem`.
- Evidência local: unit Rust 8/8 (flora-api 118), DB contracts bootstrap 15/15, oracle `15 floors intactos (174 total)`, Vitest server 40/210, client 8/46, e2e `setup-wizard` 4 passed com axe sem achados nas 3 etapas, `bun run check` 0 erros, lint/build/deny/scripts PASS.
- Mídia: kit MDMV `docs/media/setup-wizard-first-run/` (9 páginas 1400×900 + kit.json) e screenshots reais antes/depois em `.specify/validations/231-setup-wizard-first-run/screenshots/` (build base `5d27e8a4a` e head da branch em API real com DB vazia descartável).
- Limites: CI remoto/ACR/merge ficam para a etapa de PR; leitor de tela real e usabilidade com operador seguem `[NV]`.
