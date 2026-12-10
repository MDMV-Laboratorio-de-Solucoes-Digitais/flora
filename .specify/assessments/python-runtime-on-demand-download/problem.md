# Problem — Python runtime: bundle vs download on-demand

- Slug: `python-runtime-on-demand-download`
- Date: 2026-12-10
- Inputs used: `intake.md`, `research.md`, input do operador (2026-12-10).

## Problem statement (espaço do problema)
Existe incerteza sobre se o runtime Python precisa ser distribuído junto com um artefato ("extensão" não identificada) ou se pode ser obtido apenas quando necessário na primeira execução. Sem os limites do produto (qual extensão, plataforma, distribuição Python, rede/offline, política de allowlist, requisito de integridade), a decisão não pode ser tomada com segurança: a escolha errada pode aumentar custo de distribuição sem necessidade ou, inversamente, quebrar instalação/execução em ambientes restritos e ampliar risco de supply-chain.

## Affected Users & Stakeholders
- [NV] Usuários finais da extensão (instalação/primeiro uso). 
- [NV] Equipe que empacota/distribui o artefato.
- [NV] Segurança/compliance (allowlist, proveniência de binários, licenças).
- Operador/produto que precisa decidir o mecanismo de distribuição.

## Evidence of the problem
- O intake contém apenas a pergunta e nenhuma identificação de produto/plataforma. [source: intake.md]
- Padrões gerais mostram trade-offs reais (tamanho vs rede/offline/integridade/UX/licença). [source: research.md S1-S8, CL-1..CL-7]
- Ambientes com allowlist estrita exigem origens explícitas; downloads runtime adicionam superfície. [source: research.md S4,S6, CL-2,CL-6]

## Goals
- Tornar explícitos os critérios que decidem bundle vs download para o caso concreto.
- Evitar quebrar execução offline/enterprise por download implícito.
- Evitar ampliar superfície de supply-chain sem verificação pinada.

## Non-Goals
- Não escolher implementação/ferramenta neste estágio.
- Não alterar empacotamento de nenhum produto sem spec/aprovação.
- Não definir política de allowlist concreta (URLs) sem conhecer origem e artefato.

## Success Metrics
- O caso concreto nomeia: produto/extensão, plataformas, distribuição Python, caminho offline, origens permitidas, mecanismo de verificação (hash/assinatura) e UX de 1ª execução.
- A decisão `go/needs-clarification/kill` fica sustentada por evidência do caso concreto (não só padrões gerais).

## Cost of Inaction
- Pode-se manter bundle desnecessariamente (custo de tamanho) ou adotar download on-demand e falhar em ambientes reais (suporte, segurança, compliance). [INF] impacto não quantificado.

## Constraints
- Segurança: artefato baixado só pode executar após verificação de integridade/proveniência por canal confiável/pinado. [EV S3,S4]
- Operacional: allowlist exige URLs/origens conhecidas e estáveis. [EV/INF intake+research]
- Governança: não specify/implementar neste assess; R1 exigiria `Verdict: go`. [EV prompt]
- Desconhecida a constituição/stack do produto alvo (pode não ser Flora). [NV]

## "Pronto parece" (comportamento observável)
- Para o produto nomeado, um decisor consegue responder: "o Python vem empacotado?" / "é baixado?" com comportamento esperado em máquina online, offline e atrás de allowlist; e a origem/verificação do artefato está documentada.

## Open Questions (herdadas do research, sem novo destino)
- NC-1: Qual produto/artefato/extensão?
- NC-2: Qual distribuição/versão/plataformas de Python?
- NC-3: Qual usuário/rede/offline/allowlist?
