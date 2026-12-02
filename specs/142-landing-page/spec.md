# Spec — 142: Landing pública da Flora e separação do login (`/login`)

## Contexto

O branch herdado `feature/landing-page` implementa a primeira superfície pública do produto e separa a autenticação da apresentação. Esta spec consolida o que foi implementado antes de abrir o PR de entrega.

## Requisitos Funcionais

- **FR-001**: `/` (rota `(marketing)`) deve renderizar a landing pública — hero, prévia do produto, recursos, arquitetura, planos/escala, open source, CTA final, navegação e rodapé — sem exigir autenticação, com `<title>` e `description` próprios, link “Pular para o conteúdo” e âncoras `#produto`, `#recursos`, `#arquitetura`, `#escala`, `#licenca`.
- **FR-002**: o login passa a viver em `/login` (`(auth)/login/+page.svelte`, movido de `(auth)/+page.svelte`); guard do shell (`(app)/+layout.svelte`), invalidação de sessão (`+layout.svelte`) e `logout` apontam para `/login`; erros do callback vão para `/login?error=…` e são exibidos (`error.ssoFailed`).
- **FR-003**: `/login` mantém bootstrap/first-seed, login por senha e OIDC, e oferece “Voltar ao início” para `/`.
- **FR-004**: a landing é acessível e responsiva — landmark `main`, navegação móvel com rótulos, foco visível, contraste, `0` achados axe WCAG 2.2 AA em `/` e `/login`, e sem overflow em viewport móvel.
- **FR-005**: as rotas do shell (`/tasks`, `/channels`, `/files`, `/notifications`, `/select-org`, `/settings`) continuam funcionando com o novo caminho de autenticação.
- **FR-006**: evidência versionada (test-roadmap, evidence, validate, release) e sonda focada em navegador real com capturas.

## Não-objetivos

- Migrar as copys de marketing para i18n, analytics, SEO avançado, backend, testes E2E completos da suíte (a sonda cobre o roteiro).
