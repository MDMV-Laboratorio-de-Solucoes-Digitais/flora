# Problem Definition: Fricção de primeiro uso em produção

- **Slug**: 188-prod-first-run-friction
- **Created**: 2026-12-09
- **Inputs used**: intake.md | research.md | user input (relato + screenshots)

## Problem Statement

Quem entra no Flora pela primeira vez encontra padrões que ignoram o contexto já conhecido: o tema inicial não corresponde ao tema do sistema operacional da pessoa, uma conta com uma única organização ainda precisa de um clique para entrar nela, e quem administra membros não consegue refazer o acesso de uma conta removida da organização — a credencial antiga sobrevive sem que ninguém saiba a senha, o erro aparece longe do botão e o único caminho existente (desmarcar a criação de conta) não é visível sem ler esse erro fora da tela.

## Affected Users & Stakeholders

- **Users**: usuário de primeiro login (tema errado até achar `/settings`); usuário com uma só organização (clique obrigatório); admin de organização que removeu um membro e precisa readmiti-lo com acesso utilizável — [source: research.md, intake.md S-1/S-2]
- **Stakeholders**: operador/dono do produto (relato de produção); mantenedores (contratos 121/007/135/098 a superseder ou preservar explicitamente)

## Goals

- Primeira abertura coerente com a preferência já declarada no sistema operacional, sem perder a escolha manual já salva.
- Entrada imediata quando existe exatamente um destino possível, mantendo uma saída visível para trocar/criar organização.
- Recuperação de membro removido compreensível na própria tela: erro onde a ação está, caminho de reuso sem senha em uma ação, e verdade explícita sobre a senha antiga.
- Nenhuma perda das invariantes: autoridade tenant server-side, `409` anti-takeover, preferência manual salva.

## Non-Goals

- Reset/redefinição de senha por admin como fluxo de produto (item separado — ver decision.md).
- Troca da senha inicial no primeiro login (`must_change_password`, Phase 2 de 135).
- Deleção ou desativação de contas por admin (risco cross-org não avaliado).
- "Esqueci minha senha" auto-serviço por e-mail (excluído em 098).
- Mudanças de backend/migrations para tema, org única e erro de form.

## Success Metrics

- Tema: SO em modo escuro + primeira visita (sem `flora.theme`) ⇒ tema escuro desde a primeira pintura, sem flash claro→escuro (baseline hoje: claro — [EV] código).
- Org: usuário com exatamente 1 organização ⇒ chega a `/tasks` sem clique; com 0 ou ≥2 organizações, comportamento atual preservado (baseline hoje: clique sempre — [EV] código).
- Membro: submit com e-mail existente e criação marcada ⇒ erro visível **sem rolagem** a partir do botão, com foco/associação ao formulário, e ação de reuso da conta existente em no máximo 1 clique (baseline hoje: erro no topo da seção, fora do viewport na captura S-2 — [EV] código + screenshot).
- Regressão zero: testes existentes de tema (121), seleção de org (007/008), membros/senha (135/137) e axe WCAG 2.2 AA seguem verdes.

## Cost of Inaction

Cada primeiro login paga os três atritos; o de membro é o mais caro porque pode deixar uma pessoa sem acesso utilizável (senha antiga não anotada + nenhum reset de produto), empurrando o operador para o recovery por variável de ambiente com reinício do serviço.

## Open Questions

- Herdadas do intake, resolvidas no research como fatos (NC-1/NC-2/NC-3 — ver research.md); resta `[NV]`: intenção de produto sobre reset por admin (item deferido no decide) e comportamento em navegador real (FOUC/foco/SR) a validar no specify.
- `[NEEDS CLARIFICATION: a conta da screenshot teve a senha gerada reutilizada em algum outro sistema? Se sim, rotacionar fora do Flora — não bloqueia o ciclo, é higiene do operador.]`
