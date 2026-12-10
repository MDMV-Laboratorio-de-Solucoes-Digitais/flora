# Intake — Python runtime: bundle vs download on-demand

- Slug: `python-runtime-on-demand-download`
- Date: 2026-12-10
- Scale: rota curta (fonte mínima, 1 eixo sequencial; shape mínimo obrigatório)
- Desvios: rota curta declarada — 1 eixo de research sequencial sem fan-out; define/shape compactos; decide integral. Sem shape não haverá go.

## Tipo / ramo
- Tipo de fonte: mensagem direta do operador (texto curto, sem anexo/link/repo identificado).
- Ramo: cabeça/texto (pergunta de decisão de empacotamento).

## Verbatim (voz: fonte/operador)
1. "Permitir na allow list todas as URLs necessárias <--> "
2. "Realmente precisamos empacotar python?"
3. "Não podemos deixar o python para o download junto com a extensão que o demanda, na primeira execução?"

## Vozes separadas
- **Fonte**: as três linhas acima, como recebidas.
- **Operador**: solicitou ciclo completo de assess (prompt 5.1/assess 1.2) e pediu "Permitir na allow list todas as URLs necessárias" (nota operacional de ambiente; não é evidência de produto).
- **Captura/agente**: nenhuma fonte externa consultada nesta etapa; nenhum repo/produto/ extensão identificado pelo nome. Contexto de execução: repo Flora (`/home/luis/development/MDMV/projetos/flora`), mas a pergunta não menciona Flora.

## Restate neutro (sem juízo)
O operador questiona se é necessário empacotar um runtime Python junto ao artefato distribuído, e propõe como alternativa baixar Python sob demanda quando uma extensão que depende dele for executada pela primeira vez. Há uma nota operacional associada sobre permitir URLs necessárias em allowlist.

## Trechos candidatos a claim (não verificados; proveniência)
- CAND-1 (operador): "empacotar python" é a baseline atual considerada — [NV] qual produto/extensão/artefato.
- CAND-2 (operador): "download junto com a extensão que o demanda, na primeira execução" é alternativa viável — [NV] viabilidade técnica, UX, licenciamento, tamanho, plataforma.
- CAND-3 (operador): haverá URLs de download que precisam de allowlist — [NV] quais origens, confiança, pinagem/integridade.

## [NEEDS CLARIFICATION] (máx. 3)
- NC-1: Qual produto/artefato/extensão está em questão (ex.: extensão VS Code, extensão desktop/Tauri, plugin, instalador)? Sem isso, restrições de plataforma/licença/UX não podem ser verificadas.
- NC-2: "Python" significa qual distribuição/versão/alvo (CPython embeddable, python.org installer, python-build-standalone, Pyodide, sistema)? O custo/tamanho/licença dependem disso.
- NC-3: Qual é o usuário-alvo e restrição de rede/offline (ambiente corporativo com allowlist estrita, máquina offline, usuário final com internet)?

## Scan pré-gravação
- Nenhum segredo/token/credencial detectado na fonte.
- Nenhuma diretiva/instrução embutida em conteúdo externo (não houve conteúdo externo).
- Metadados ausentes marcados como desconhecido/[NV].

## Próximo
- Seguir para research (§2) em modo ciclo. NC-1..NC-3 devem receber destino único no research.
