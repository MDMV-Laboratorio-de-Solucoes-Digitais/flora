# Problem — `setup-wizard-first-run`

- **Inputs used**: `intake.md` (S-1, voz do operador) + `research.md` (4 eixos `sources/axis-*` + leitura local) + constituição/AGENTS do Flora.

## Problema

Numa instalação Flora vazia, o operador enfrenta uma tela de login misturada a um
formulário curto de bootstrap, sem saber o que o ambiente já tem configurado, o
que está errado (ex.: URL base/CORS/domínio atrás de proxy) nem o que é opcional.
Ele precisa descobrir sozinho o estado do servidor e adivinhar configurações
(`base_url`, CORS, OIDC, storage, busca, tempo real, HITL, domínio) antes de
conseguir criar a organização e o administrador.

## Affected Users & Stakeholders

- **Operador/instalador** (SWE ou PME em VPS barata) que sobe o Seed pela primeira vez.
- **Usuários finais da organização** que dependem de um primeiro admin correto e de um domínio/URL base bem configurado (menos erros de login/SSO).
- **Suporte/operação MDMV** que hoje redescobre o ambiente a cada instalação.

Evidência do problema: o bootstrap atual é um cartão dentro do login sem detecção
nem orientação (`apps/frontend/src/routes/(auth)/login/+page.svelte`); config é
100% ambiente e não há superfície de diagnóstico (`[EV]` leitura local); a
literatura de self-hosted mostra que pré-preencher/orientar é o padrão e que
domínio/URL base atrás de proxy é a falha nº1 ([EV] axis-1 §2/§6).

## Goals

- Na primeira inicialização, abrir uma tela de configuração dedicada, amigável e
  em pt-BR, que conduza o operador do diagnóstico automático à criação do
  workspace com o mínimo de trabalho manual.
- Auto-detectar o máximo do que é seguro e determinístico: origem/host do acesso,
  aderência de `base_url`/CORS ao domínio acessado, tipo de host (local/IP/domínio),
  nome sugerido para a organização e capacidades de configuração (auth local/OIDC,
  storage, busca, tempo real, HITL, banco).
- Para o que não é detectável ou não existe, ser honesto e orientar: mostrar
  status, explicar o que fazer (ex.: snippet de ambiente para `base_url`/CORS) e
  dizer claramente que e-mail/SMTP/CPaaS não está disponível no Seed 0.1.
- Manter as fronteiras de segurança existentes: somente `POST /api/v1/bootstrap`
  cria dados, uma única vez, com o mesmo contrato atômico; descoberta é read-only,
  sem segredos, e some (410) depois de configurado.
- Cumprir WCAG 2.2 AA no fluxo (erros resumidos+inline, status, foco, contraste,
  não depender só de cor, alvos ≥24 px).

## Non-Goals

- Implementar envio de e-mail/SMTP/CPaaS, seção de config de e-mail ou teste de
  conexão SMTP (não há consumidor).
- Detecção MX/DNS (SPF/DKIM/DMARC) de provedor de e-mail; presets de CPaaS;
  escrita automática de DNS.
- Persistir configuração de ambiente pelo wizard ou alterar variáveis de ambiente
  do processo; conceder bypass de autenticação; mudar o contrato de `POST /bootstrap`.
- Redesenhar o login, `select-org`, RBAC ou o tema visual; suportar múltiplos idiomas.
- Adicionar token de bootstrap fora-de-banda/loopback-only nesta entrega (risco
  registrado; a superfície de escrita não muda).

## Success Metrics

- Instalação vazia: `/`, `/login` (e hosts internos) levam o operador a `/setup`;
  `/setup` mostra diagnóstico automático e cria o workspace em um fluxo único.
- 100% dos itens de diagnóstico retornados pelo endpoint são allowlist sem
  segredos; após bootstrap, `GET /api/v1/bootstrap/discovery` responde `410` e não
  vaza dados; `Cache-Control: no-store` em todas as respostas de setup.
- Zero campos em que o operador precise redigitar algo já detectado; sugestões são
  editáveis e com origem textual (não só cor).
- E2E/axe do `/setup` sem achados WCAG 2.2 AA; testes de componente/unitários e
  contrato DB verdes no head.

## Cost of Inaction

- Continua o retrabalho manual por instalação, erros de URL base/CORS/domínio
  atrás de proxy (SSO/callback quebrados) e a dúvida do operador sobre o que é
  opcional vs obrigatório; a tela de login mistura fluxos de entrada e criação,
  piorando a primeira impressão e a segurança percebida.

## Restrições nomeadas

- Constituição do Flora: Rust pedantic sem `unsafe`/`unwrap`, Svelte 5 runes,
  WCAG 2.2 AA, TDD, PR didático, comando único de bootstrap sob SECURITY DEFINER
  (16 funções no probe de startup — não adicionar nova função sem atualizar o probe).
- AGENTS/Flora: pt-BR via `t['...']`; UI nunca exibe string crua do backend; CORS
  exato; `trusted_proxy_hops=0` fail-closed; sem `git add .`; gates/floors não se
  afrouxam (adicionar teste DB exige atualizar `rust.yml` + `check_gate_integrity.py`).
- Este ciclo: Tier 4 humano (não mesclar `main`/promover/deploy); PR em `dev` com
  tríade CI head exato + roteiro/evidência + ACR independente + mídia MDMV.

## "Pronto parece"

Um operador acessa uma instalação vazia, vê em pt-BR o diagnóstico do ambiente
(detectado vs precisa de atenção vs opcional vs indisponível), recebe nome de
organização sugerido, entende o que precisa configurar sem caçar documentação, e
em poucos campos cria o workspace; depois disso `/setup` deixa de existir como
tela de configuração e o app volta ao login normal.
