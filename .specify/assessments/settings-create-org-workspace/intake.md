# Intake: Criar Organização/Workspace em Settings não dá retorno

- **Data**: 2026-12-16 · **Modo**: ciclo (segue direto para research)
- **Slug**: `settings-create-org-workspace`
- **Tipo/ramo classificado antes de extrair**: bug reportado em produto (texto + captura de tela), com pedido de decisão (assess).
- **Desvios**: rota curta (§6) declarada — evidência concentrada em código local + doc primária única; research rodou sequencialmente sem fan-out (eixos fundidos), shape mínimo com ≥2 opções, decide integral. Nada silencioso: este registro é o dado auditável do atalho.
- **Degradação declarada**: `PROMPT_INTAKE.md` não existe neste repo; usei o fallback mínimo do prompt de ciclo (§1). Ficaram de fora os ramos específicos por mídia e as escadas E/N detalhadas; verbatim tipado, três vozes, restate neutro e quarentena foram preservados.

## Fonte (verbatim tipado)

- [SWE, 2026-12-16]: "Criar Organização e Criar Workspace (print em anexo) não fez nada."
- [SWE]: "\"needs-clarification\" não é um veredito!!! ---> Executar quantas etapas, atividades, pesquisas, rodadas e entrevistas forem necessárias para tomar uma decisão, quer seja um go -integral, pleno, parcial, estreito, condicional - um DEFER com gatilho definido, ou mesmo kill, com motivos explicados claramente."
- [SWE]: "--> Permitir na allow list todas de research as URLs necessárias <--" (autorização explícita para pesquisa web neste ciclo).

## Captura (screenshot, transcrita como texto)

Tela `https://flora-staging-web.mdmv.qzz.io/settings`, usuária `qa-staging@mdmv.qzz.io` (sidebar do app visível). Dois cartões:
- "Criar organização" com Nome da organização = `<<<Staging>>> - MDMV - <<<Staging>>>` e botão "Criar".
- "Criar workspace" com Nome do workspace = `<<<Staging>>> - Flora Workspace - <<<Staging>>>` e botão "Criar".
- Nenhuma mensagem de erro ou sucesso visível; os valores permanecem nos campos.

## Operador (diretiva)

- Decidir de forma definitiva após pesquisa suficiente (go/DEFER/kill motivados) em vez de devolver perguntas.
- Pesquisa web permitida para este ciclo.

## Restate neutro (sem juízo)

Clicar "Criar" nos formulários de organização e de workspace da tela de configurações de staging não produz efeito visível ao usuário; pede-se uma disposição decidida sobre o que fazer.

## NCs (máx. 3, destino único atribuído no research)

- **NC-1** [NV]: a causa da falha do workspace não é determinável só pelo print (pode ser sessão sem org, permissão de papel, validação ou erro engolido).
- **NC-2** [NV]: os botões foram efetivamente clicados (estado do print pode ser pré-clique).
- **NC-3** [NV]: a sessão de `qa-staging` é org-scoped e qual o papel dela nessa org.
