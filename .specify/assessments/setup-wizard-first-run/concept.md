# Concept — `setup-wizard-first-run`

**Inputs used**: `intake.md`, `research.md`, `problem.md`.

## Options considered

### Option A — Wizard dedicado `/setup` + descoberta read-only (recomendado)

- **Conceito (comportamento observável)**: numa instalação vazia, abrir a raiz ou
  o login leva a uma tela de configuração própria em pt-BR, em etapas: (1) o Flora
  mostra o que detectou do ambiente (domínio/origem, URL base e CORS aderentes,
  nome sugerido da organização, estado de cada integração: auth local/OIDC,
  banco, storage, busca, tempo real, HITL, e-mail como indisponível no Seed) com
  status claros e trecho de configuração copiável quando precisa de atenção;
  (2) o operador confirma/edita nome da organização e dados do admin (e-mail +
  senha com gerador existente); (3) revisa um resumo e cria o workspace. Depois
  de criado, `/setup` redireciona ao login e a descoberta responde vencida.
- **Appetite**: `medium` (budget, não estimativa) — 1 endpoint read-only + 1 rota
  Svelte + testes + mídia; sem dependência nova, sem migration, sem mudar o
  contrato de bootstrap.
- **Trade-offs**: mais superfície de UI/testes que um cartão; precisa manter
  paridade pt-BR/WCAG; a detecção é de ambiente (não de credenciais de terceiros).
- **Rabbit holes**: querer "adivinhar" SMTP/CPaaS/DNS; persistir env pelo browser;
  transformar a tela em painel de configuração permanente.
- **O que derruba**: exigir prova de entrega de e-mail no primeiro run (sem
  consumidor) ou depender de headers para decisão de segurança.

### Option B — Menor coisa viável: melhorar o cartão de bootstrap no login

- **Conceito**: manter o cartão inline no login e acrescentar textos de ajuda,
  nome sugerido e um resumo estático de variáveis de ambiente; sem rota `/setup`
  nem endpoint de descoberta (o frontend só chama `/bootstrap/status`).
- **Appetite**: `small`.
- **Trade-offs**: entrega pouco do pedido ("tela de configuração amigável",
  auto-diagnóstico, mínimo trabalho); mistura entrada e criação; sem dados reais
  de aderência de CORS/URL base/serviços (não vê a config do servidor).
- **Rabbit holes**: nenhum; mas o valor é marginal.
- **O que derruba**: operador continua sem saber o que o servidor detectou.

### Option C — Configuração completa com SMTP/CPaaS/DNS e persistência

- **Conceito**: adicionar seção de e-mail/SMTP ao config + API admin para gravar
  config + lookup MX/DoH + presets de provedores + botão de teste SMTP + wizard.
- **Appetite**: `large`.
- **Trade-offs**: maior valor futuro, mas hoje não há envio de e-mail (sem
  consumidor) → configuração morta; introduz rede externa/SSRF, segredos em
  repouso, migração de schema, rate limits e superfície admin; conflita com
  80/20 e com o Seed enxuto.
- **Rabbit holes**: detectar CPaaS por DNS (não é possível com confiança), testar
  portas bloqueadas, escrever DNS automaticamente.
- **O que derruba**: a ausência de consumidor e o custo/risco desproporcional.

## Recommended option: A

Wizard dedicado `/setup` com endpoint read-only de descoberta, reaproveitando o
`POST /api/v1/bootstrap` existente; e-mail/SMTP/CPaaS aparece como indisponível
com orientação honesta, e detecção MX/CPaaS fica para quando existir envio.

## Fora do shape:

- Envio de e-mail/SMTP/CPaaS, seção de config de e-mail, teste SMTP, presets,
  lookup MX/DNS/DoH, SPF/DKIM/DMARC.
- Persistir configuração de ambiente pelo wizard; alterar `POST /bootstrap` ou o
  probe de 16 funções; migration; nova dependência Rust/JS.
- Token de bootstrap fora-de-banda/loopback-only, restringir `POST /bootstrap` por
  janela de tempo ou mudar CORS default (risco registrado; mudança de política).
- Redesign do login/landing além do redirecionamento de primeira execução;
  multi-idioma; painel de configuração permanente.

## Assumptions to Validate

- O endpoint pode responder apenas enquanto a instalação está vazia e retornar
  `410 Gone` depois, sem quebrar o fluxo de login atual (`/bootstrap/status`) nem
  os contratos existentes.
- `Origin` (quando presente) + `Host`/`X-Forwarded-Proto` só com
  `trusted_proxy_hops>0` são suficientes para sugestões úteis sem virar decisão
  de segurança; em dev (`:4173`→`:3000`) e em produção mesma origem não geram
  falso "precisa de atenção".
- O wizard em 3 etapas com `PasswordGeneratorField` e resumo atende WCAG 2.2 AA
  (erro resumido + inline, foco, `role=status`, ícone+texto, alvos ≥24 px) sem
  introduzir componente de formulário novo.
- O redirecionamento de `/login` e `/` (landing) para `/setup` quando vazio não
  quebra e2e/unit existentes (o spec de login atual será atualizado para o novo
  comportamento) e respeita `hostRouting`.
- A mídia do PR (renderer determinístico MDMV do dark-factory + screenshots reais
  do app em dev) é aplicável com `docs/media/setup-wizard-first-run/`.
