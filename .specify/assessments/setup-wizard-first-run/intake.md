# Intake — setup-wizard-first-run

- **Data**: 2026-12-28
- **Slug**: `setup-wizard-first-run`
- **Tipo**: `new-capability` (ideia crua do operador; ramo A — cabeça/texto colado)
- **Branch/worktree**: `dev` (checkout principal); sem branch própria nesta fase.
- **Alvo**: `flora` (workspace Rust/Axum + SvelteKit/Svelte 5), `origin/dev@5d27e8a4a`, `github/dev@5d27e8a4a`.
- **Origem**: mensagem do operador nesta sessão (2026-12-28), dentro do prompt de ciclo de desenvolvimento v6.0.0.
- **Status da fonte**: `ativa` · **capturado_em**: 2026-12-28

## Ficha da fonte

| Campo | Valor |
|---|---|
| S-1 | Mensagem do operador (texto colado, `verbatim`), 2026-12-28 |
| Autor/publisher | operador (SWE MDMV) |
| Data de publicação | 2026-12-28 |
| Idioma | pt-BR |
| Estado | ativa |

## Idea (as captured)

> Na primeira inicialização, abrir tela de configuração o mais amigável possível, inclusive tentando identificar automaticamente o máximo das configurações disponíveis e possíveis (STMP_HOST / CPaaS / domínios, etc, etc, etc - (ou "adivinhar", ou "sugerir", "indicar" e orientar, quanto não conseguir identificar - preferencialmente fazendo o máximo do trabalho possível, deixando o mínimo de trabalho possível para o operador))

Proveniência: transcrição fiel do pedido do operador (S-1). Nenhuma diretiva embutida detectada (`[INJ]`: nenhum).

## Restated (neutro)

O operador deseja que a primeira inicialização de uma instalação Flora vazia
abra uma tela de configuração amigável que detecte automaticamente o máximo de
configurações possível (host SMTP/CPaaS, domínios e outras) e, quando não for
possível detectar, oriente com sugestões/indicações, deixando o mínimo de
trabalho manual para o operador.

## Origin & Context

- **Quem**: operador (SWE MDMV), no ciclo de desenvolvimento de 2026-12-28.
- **Quando**: 2026-12-28.
- **Gatilho**: operador pede melhoria da primeira experiência de configuração do
  Flora (hoje a instalação vazia exibe um cartão de bootstrap dentro do login).

## Três vozes

- **Fonte (operador)**: o pedido acima, sem ampliação; é ideia crua e não
  afirma viabilidade, desenho ou prazo.
- **Operador/governança** (do prompt de ciclo v6.0.0): Tier 4 é humano (nunca
  mesclar `main`, promover `dev→main`, deploy, envio externo, mudar policy);
  evidência `[EV]/[NV]/[INF]`; PR didático com mídia visual MDMV; o estado final
  aceitável exige PR de promoção babysitado até GREEN; relatório de progresso
  ao fim do ciclo.
- **Captura local** (leitura do disco do alvo, sem execução — `[NV: leitura
  local sem comando reproduzível]`; detalhes no research):
  - Flora tem `POST /api/v1/bootstrap` (uma vez por instalação; cria org,
    admin, workspace) e `GET /api/v1/bootstrap/status` (`available: bool`),
    em `flora-api/src/routes/bootstrap.rs`.
  - O frontend tem a tela de bootstrap embutida no cartão de login
    (`apps/frontend/src/routes/(auth)/login/+page.svelte`), sem passo de
    diagnóstico/descoberta e sem tela própria.
  - A configuração é por ambiente (Figment; oito seções: `app`, `hitl`,
    `bootstrap`, `database`, `oidc`, `storage`, `search`, `messaging`); não há
    seção de e-mail/SMTP/CPaaS no código (`git grep` vazio para smtp/cpas).
  - O frontend fala com a API por `API_BASE_URL` (runtime `config.js` →
    `VITE_API_URL` → default), com CORS exato em `app.cors_origins`.
  - O repo tem `AGENTS.md`, constituição v1.3.0, gates CI (`rust.yml` com
    floors de contratos DB, `ci.yml` frontend) e exige tríade CI+roteiro+ACR
    para merge em `dev`.

## Type

`new-capability` (capacidade nova de primeira configuração; há também um
componente de melhoria de UX sobre o bootstrap existente).

## First-Glance Unknowns

- **NC-1 (C1 research)**: o que é realisticamente detectável/automatizável no
  primeiro uso (ambiente, URL base/CORS/domínio, serviços opcionais, OIDC,
  provedor de e-mail via domínio) e o que depende de decisão do operador?
- **NC-2 (C1 research)**: o Flora hoje **não tem** e-mail/SMTP/CPaaS; como
  tratar `SMTP_HOST`/CPaaS citados nativamente pelo operador sem inventar
  configuração sem consumidor — orientar/declarar indisponível ou incluir?
- **NC-3 (C1 research)**: quais restrições de segurança/UX valem para um
  endpoint público de descoberta pré-setup (o que pode ser exposto, quando
  desligar, como não confiar em headers) e qual o padrão de acessibilidade
  WCAG 2.2 AA / fluxo do wizard?

## Manifesto de perdas

Nenhuma (fonte textual integral colada pelo operador).
