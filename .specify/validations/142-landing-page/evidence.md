# Evidence — 142: Landing pública da Flora e separação do login (`/login`)

- **Data**: 2026-12-02 · **Branch**: `feature/142-landing-page` (herdado de `feature/landing-page`) · **Base**: `dev@b6aace9854` (merge limpo)
- **Venue**: host local; preview do build em `127.0.0.1:4173`. A sonda emula `prefers-reduced-motion: reduce` para que o `Reveal` (progressive enhancement) renderize todas as seções já no primeiro frame — o que torna a auditoria axe e as capturas determinísticas e completas. A API não foi necessária para o roteiro: `/login` degrada graciosamente quando `/api/v1/bootstrap/status` não responde (`canBootstrap=false` → formulário de login). O binário da API foi construído (`cargo build -p flora-api`, RC 0) mas o probe rodou sem ele; o ramo “primeiro seed” do bootstrap é coberto pelo E2E do repositório.
- **Contenção de host**: outras sessões omp rodaram builds Rust pesados (load 20–130); os gates e o probe foram executados em fila única.
- **Capturas**: `landing-desktop.png` é downscale palette para 1100 px a partir do viewport de 1440; `landing-mobile.png` mantém 390 px nativos; `landing-mobile-menu.png` é o viewport com menu aberto.

| # | Comando / ação | Saída observada | PASS/FAIL | Captura/artefato |
|---|---|---|---|---|
| 1 | `bun run check` | `0 ERRORS 0 WARNINGS` (4918 arquivos) | PASS | — |
| 2 | `bun run lint` | prettier + eslint limpos | PASS | — |
| 3 | `bun run test:unit -- --run --project server` | `25 arquivos / 111 testes passed` | PASS | — |
| 4 | `bun run build` | `✔ done` (adapter-node) | PASS | — |
| 5 | `/` desktop 1440×900 | título `Flora Workspace — código aberto para a sua empresa`; 7 seções em `<main>`; skip link presente; sem overflow horizontal | PASS | `captures/landing-desktop.png` |
| 6 | `/` mobile 390×844 | menu abre (“Abrir menu”) e mostra “Entrar”; sem overflow horizontal; capturas: viewport com menu aberto e página inteira com todas as seções | PASS | `captures/landing-mobile-menu.png` (viewport), `captures/landing-mobile.png` (página inteira) |
| 7 | `/login` | “Voltar ao início” com `href="/"`; formulário de login renderizado | PASS | `captures/login.png` |
| 8 | `/login?error=state_mismatch` | mensagem `error.ssoFailed` visível | PASS | — |
| 9 | axe WCAG 2.2 AA em `/` (desktop), as **4 abas** do painel de produto, `/login` e `/` (mobile), com `prefers-reduced-motion: reduce` (todos os `Reveal` renderizados) e após scroll completo | `sem achados` em todos os pontos | PASS | — |
| 10 | `/tasks` sem sessão | redireciona para `/login` (`http://127.0.0.1:4173/login`) | PASS | — |
| 11 | Sonda focada (Chromium real, sem sessão; 3 execuções) | **12/12 checks PASS** na execução final | PASS | script efêmero removido |
| 12 | Axe antes do scroll (execução inicial) vs depois | A execução inicial cobria só o acima da dobra (`Reveal` mantém `opacity-0` fora da viewport e axe trata como oculto). Após scroll completo apareceram 2 violações `color-contrast` (4.47 em `text-ink/60` e 2.49 nos rótulos `text-ink/40`), corrigidas para `text-ink/70`; reexecução final sem achados | PASS | — |

## Cobertura dos requisitos

- **FR-001**: rota `(marketing)/+page.svelte` pública com `<title>`/`description`, skip link, 7 seções e âncoras (`#produto`, `#recursos`, `#arquitetura`, `#escala`, `#licenca`).
- **FR-002**: login em `(auth)/login/+page.svelte`; guard do shell, invalidação e logout apontam para `/login`; callback erra para `/login?error=…`; nenhum `goto('/')` remanescente.
- **FR-003**: `/login` mantém bootstrap/first-seed, senha e OIDC, com “Voltar ao início”.
- **FR-004**: axe sem achados em `/`, `/login` e mobile; skip link, landmarks e menu acessível.
- **FR-005**: `/tasks` sem sessão redireciona para `/login`; as demais rotas do shell foram ajustadas no mesmo commit herdado (sem mudança de contrato).
- **FR-006**: este documento, `test-roadmap.md`, `validate.md`, `release.md` e 4 capturas versionadas.

## `[NV]`

- CI remoto no head do PR, ACR pós-push, promoção `dev -> main` e deploy em produção.
- Variante “primeiro seed” do `/login` (requer banco vazio + API) não foi exercitada nesta sonda; coberta pelo E2E do repositório.

## Correção - 2026-12-02 (ACR de promoção)

A linha 5 (título customizado) estava incorreta: `app.html` mantinha `<title>Flora</title>` **antes** de `%sveltekit.head%`, e o navegador expõe o primeiro título (`document.title = "Flora"`). O título customizado ficou após o `head` (fallback) no ciclo `143-orphan-replies`, que revalidou `document.title` em `/` [EV do ciclo 143].
