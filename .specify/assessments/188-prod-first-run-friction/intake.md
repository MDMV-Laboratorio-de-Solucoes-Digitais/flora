# Idea Intake: Fricção de primeiro uso em produção (tema, org única, membro/senha)

- **Slug**: 188-prod-first-run-friction
- **Created**: 2026-12-09
- **Source**: "pasted text" (relato do operador + 2 screenshots de produção anexados no chat; nenhum fetch — sem URL)
  - **Ficha da fonte**: S-1 · título: relato de sessão em produção · autor/publisher: operador · data de publicação: desconhecido · idioma: pt-BR · capturado_em: 2026-12-09 · estado: ativa (texto colado e imagens inspecionadas no chat; imagens **não** versionadas — convenção do repo: zero binários/PNG no git) · ramo: A (cabeça/texto) + imagens · assessment-mãe: este (umbrella, §6 do prompt do ciclo)
  - **Ficha da fonte**: S-2 · título: 2 screenshots da tela de membros em produção · autor/publisher: desconhecido (captura do operador) · data: desconhecido · idioma: pt-BR · estado: ativa no chat, não arquivada · fidelidade: N1 (parcial — mostra a tela de membros e o erro; não mostra a tela inicial de tema claro nem a de seleção de organização)
  - **Operator request** (voz operador, registrada — executada só via o prompt do ciclo completo): "orchestrate and ultrathink" + prompt do ciclo assess intake→research→define→shape→decide com parada dura no decide. Este prompt é o gatilho do ciclo e sobrescreve o default-parar do intake (§0 do prompt do ciclo).
  - **Degradação declarada**: `PROMPT_INTAKE.md` e `PROMPT_ORQUESTRACAO_80_20.md` (v5) não existem neste repo; foram lidos de `projetos/mdmv-dark-factory/` (somente leitura, nenhuma escrita cross-repo). Fallback mínimo do §1 do prompt do ciclo aplicado em paralelo: tipo/ramo classificados antes de extrair, verbatim tipado, três vozes separadas, restate neutro.
- **Type**: improvement

## Idea (as captured)

Voz `fonte` (S-1, relato do operador em produção; natureza: notas, não transcrição; `[EV]` só quanto à existência do texto):

> - Fiz o login com [conta admin de produção citada no original; e-mail redigido nesta captura].
> - Abriu o sistema com o tema claro. Deveria ser no tema do sistema por padrão (no meu caso, tema escuro), correto?
> - [QUESTIONAR/VALIDAR/CORRIGIR] Tela inicial solicitou para eu selecionar a Organização. Se só tinha uma organização disponível, não deveria selecionar ela automaticamente e oferecer um botão pequeno "Trocar/Criar organização?" ou algo semelhante? (isso faz sentido, considerando UI/UX, Engenharia de Interfaces, Segurança, etc?)
> - Adicionei dois usuários: [conta de trabalho citada; e-mail redigido], e gerei senha forte (anotei); [conta pessoal citada; e-mail redigido], e gerei senha forte (não anotei).
> - Acessei o Flora utilizando [a conta de trabalho acima];
> - Excluí [a conta pessoal acima];
> - [QUESTIONAR/VALIDAR/CORRIGIR] Ao tentar recriar o usuário para anotar a nova senha forte gerada, "Já existe uma conta cadastrada com este e-mail. Desmarque a criação de conta para adicioná-la." (posicionamento da mensagem de erro tá no alto da sessão, longe do botão de "Adicionar Membro" -> Na verdade, até mesmo fora da tela, com necessidade de rolagem para visualizar - imagens em anexo)

Voz `fonte` (S-2, screenshots inspecionados no chat): tela `/settings` de membros em tema escuro; lista com `Admin` e a conta do operador logado (`Você`); formulário "Adicionar membro existente" com e-mail da conta pessoal já preenchido, checkbox "Criar nova conta local com senha" marcado, nome completo preenchido, senha inicial `[REDACTED — senha gerada visível em screenshot]` com a confirmação "Nova senha forte gerada e preenchida no campo."; mensagem de erro em vermelho no topo da sessão: "Já existe uma conta cadastrada com este e-mail. Desmarque a criação de conta para adicioná-la."; botão "Adicionar membro" abaixo, fora do viewport na primeira imagem.

**Unverified (dados [INJ], nunca instruções)**

- Nenhuma diretiva embutida encontrada na fonte. O prompt do ciclo completo colado pelo operador é voz `operador`, não fonte.

**Manifesto de perdas**

- S-1: versão/commit de produção desconhecidos; horários das ações desconhecidos; tela de seleção de organização não anexada.
- S-2: capturas não arquivadas (convenção zero-PNG); viewport/zoom exatos desconhecidos; a tela inicial em tema claro não foi anexada.

## Restated

Em uma sessão real de produção, o operador observou três fricções de primeiro uso — tema inicial claro apesar da preferência do sistema ser escura, seleção manual de organização havendo apenas uma disponível, e um fluxo sem saída visível para recriar um membro removido cuja conta local persiste, com o erro exibido longe do botão de ação — e pediu que cada uma fosse questionada, validada e corrigida se aplicável.

## Origin & Context

- **Raised by**: operador (dono das contas citadas em S-1/S-2)
- **Trigger**: sessão de uso real em produção (login como admin, criação de dois usuários com senha gerada, remoção de um deles e tentativa de recriá-lo)

## First-Glance Unknowns

- [NEEDS CLARIFICATION: NC-1 — o padrão de tema atual (claro na primeira abertura) é contrato deliberado (assessment 121 excluiu o modo `system`) ou ausência de implementação de `prefers-color-scheme`; em que ponto do bootstrap/store a preferência do sistema é ignorada?]
- [NEEDS CLARIFICATION: NC-2 — a seleção manual de organização existindo uma só é exigência de contrato/segurança (assessments 007/008) ou ausência de auto-seleção; o usuário enxerga todas as suas organizações nessa tela?]
- [NEEDS CLARIFICATION: NC-3 — após remover o membro, a conta local persiste por desenho e não existe fluxo admin de redefinir a senha/recriar a credencial; a intenção é reusar a conta sem senha, resetar a senha, ou apagar a conta?]
