# Concept — Python runtime: bundle vs download on-demand

- Slug: `python-runtime-on-demand-download`
- Date: 2026-12-10
- Inputs used: `intake.md`, `research.md`, `problem.md`.

## Options (2-3; inclui menor viável)

### Opção A — Manter Python empacotado (do-nothing / menor mudança)
- Conceito: o artefato continua distribuindo o runtime Python necessário junto com a entrega; nenhuma busca em rede na 1ª execução.
- Appetite: small (budget) — nenhuma nova superfície de download.
- Trade-offs: + funciona offline/determinístico; + sem allowlist de download runtime; − artefato maior; − atualização do runtime exige novo release.
- Rabbit holes: otimização de tamanho/strip sem conhecer o produto.
- O que a derruba: se o tamanho/latência de distribuição for inaceitável e o ambiente tiver rede confiável+origens aprovadas.

### Opção B — Download on-demand na 1ª execução (proposta do operador)
- Conceito: na primeira execução da extensão que demanda Python, o app baixa um runtime pinado de origens pré-aprovadas, verifica integridade/proveniência, instala em cache local e só então executa; execuções seguintes reutilizam cache.
- Appetite: medium (budget) — requer mecanismo de download, verificação, cache, UX de progresso, retry/rollback.
- Trade-offs: + artefato inicial menor; + permite atualizar runtime por canal controlado; − falha offline/allowlist/proxy; − superfície de supply-chain; − complexidade operacional.
- Rabbit holes: auto-update silencioso, "latest", baixar deps soltas sem lock/hash, executar antes de verificar.
- O que a derruba: requisito offline/airgapped; ausência de origem confiável pinada; impossibilidade de obter allowlist estável; equipe sem capacidade de manter verificação/rollback.

### Opção C — Híbrido (launcher pequeno + pacote offline opcional/mirror interno)
- Conceito: distribuir launcher pequeno; preferir pacote local/mirror interno aprovado (ou bundle opcional) e usar download público só quando explicitamente habilitado e verificável.
- Appetite: large (budget) — combina dois caminhos de distribuição.
- Trade-offs: + cobre enterprise/offline e online; − mais matriz de teste/suporte; − risco de dois caminhos divergirem.
- Rabbit holes: suportar N mirrors sem contrato.
- O que a derruba: produto sem canal de distribuição corporativo/mirror; custo de suporte maior que benefício.

## Recommended option
- Recommended option: **none** (no momento).
- Motivo: o produto/extensão, distribuição Python, plataformas e restrições de rede/offline são desconhecidos (NC-1..NC-3). Sem isso, escolher B pode violar offline/segurança e escolher A/C pode ser desperdício. Recomendação condicionada: se o alvo for offline/enterprise com allowlist estrita → A; se for online com controle de origem+hash+assinatura e UX de primeira execução aceitável → B; se misto → C. Mas isso é condicional, não decisão.

## Fora do shape
- Seleção de versão/distribuição Python concreta.
- Lista de URLs/allowlist.
- Implementação de downloader/verificador/cache.
- Mudança de CI/release/licença.

## Assumptions to Validate (para um futuro specify, se houver)
- Identidade do produto/extensão e consumidor real.
- Matriz de plataforma (Windows/macOS/Linux) e arquitetura.
- Requisito offline/airgapped e ambiente de allowlist/proxy.
- Origem dos artefatos Python (python.org, python-build-standalone, mirror interno) e licença.
- Mecanismo de integridade (SHA-256/assinatura) pinado fora do artefato baixado.
- Comportamento de primeira execução (progresso, falha, retry, rollback, espaço em disco).
- Tamanho atual do bundle e dor real medida.
