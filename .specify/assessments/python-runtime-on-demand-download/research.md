# Research — Python runtime: bundle vs download on-demand

- Slug: `python-runtime-on-demand-download`
- Date: 2026-12-10
- Evidence confidence (overall): **low** (produto/extensão alvo desconhecido; evidência é de padrões gerais, não do caso concreto)
- Pergunta decisória: Que evidência separaria `go` (baixar Python sob demanda na 1ª execução) de `needs-clarification`/`kill` para o artefato real? Critério de parada: saber (a) se o alvo tem consumidor/ambiente com rede+allowlist controlável, (b) distribuição Python/licença/arquitetura alvo, (c) requisito offline/enterprise, (d) superfície de integridade/atualização.

## Camada por eixo (rota curta, 1 eixo; Desvios declarados no intake)
| Eixo | Pergunta | Responsável | Destino NC | Selos |
|---|---|---|---|---|
| `tradeoffs-empacotamento-vs-download` | Quais trade-offs verificáveis distinguem bundle vs download-on-demand para runtimes Python em apps/extensões? | orquestrador (sequencial) | NC-1/NC-2/NC-3 permanecem bloqueantes de produto; respondidas apenas no nível de padrões gerais | [EV] docs/fontes primárias acessadas; [NV] caso concreto |

## Registro de claims (montado no research)
| ID | Afirmação | Selo | Destino |
|---|---|---|---|
| CL-1 | Download-on-demand reduz tamanho inicial mas exige rede, UI de progresso, cache local e falha tratável na 1ª execução. | [EV] | sustenta opções/risco |
| CL-2 | Instalação segura exige artefatos pinados e verificação de hash/assinatura obtida por canal separado/pinado; hash publicado junto ao artefato não basta. | [EV] | sustenta risco de segurança |
| CL-3 | `pip --require-hashes`/pip secure installs exigem hashes para todas as deps e requisitos pinados; `uv tool install` não verifica hashes mesmo com constraints (conforme fonte). | [EV] | sustenta risco operacional |
| CL-4 | Para apps desktop que precisam plugins/extensibilidade Python, padrão recomendado é uv assinado+versão pinada + lock/hash-pinned + interpreter/venv em dado de usuário; PyInstaller/freeze conflita com plugins em runtime. | [EV] | carregável só como padrão geral; [NV] aplicabilidade ao alvo |
| CL-5 | Empacotamento aumenta tamanho (dezenas/centenas de MB a GB conforme deps) e traz overhead operacional (assinatura, AV false positives no onefile etc.). | [EV] | sustenta trade-off |
| CL-6 | Downloads em runtime trazem implicações de segurança/licenciamento/disponibilidade; no ecossistema Omniverse Kit, runtime pip install é desaconselhado para shipping por disponibilidade/ataque/licença. | [EV] | sustenta risco |
| CL-7 | O produto/extensão, distribuição Python, plataformas, offline/enterprise e consumidor real são desconhecidos. | [NV] | bloqueante (NC-1..3) |

## Users & Demand
- [NV] Usuário real, produto e extensão não identificados. Demand observada: apenas a pergunta do operador (desejo declarado de reduzir empacotamento), sem evidência de dor medida (tamanho, falha, custo). Confidence: low.

## Prior Art
- PyApp (launcher leve): binário pequeno; por padrão baixa interpreter/deps na 1ª execução e cacheia; pode embutir tudo ao custo de binário maior. [source: https://pydevtools.com/handbook/explanation/how-do-i-ship-a-python-application-to-end-users/ (2026-04-29, consultado 2026-12-10)] Confidence: medium.
- Datasette Desktop/Spyder migraram de freeze para PBS+venv/conda por necessidade de instalar plugins Python em runtime. [source: https://raw.githubusercontent.com/jlevy/tbd/f9ae73349883855df80006a287f435a04923777e/packages/tbd/docs/guidelines/desktop-python-runtime-patterns.md (commit f9ae733, 2026-11-09; consultado 2026-12-10)] Confidence: medium.
- python-build-standalone/uv: padrão de interpreter relocável + install pinado em app data. [source: mesma guideline acima] Confidence: medium.
- PEP 773 (Python install manager Windows): embeddable distro permanece; runtime installs acessíveis/modificáveis pelo usuário; aquisição HTTPS com hashes quando feed fornece; sem verificação third-party hospedada no PyManager. [source: https://peps.python.org/pep-0773/ (Status Final, Resolution 2025-04-25; consultado 2026-12-10)] Confidence: medium.

## Market & Context
- Restrição de rede/allowlist corporativa torna download-on-demand operacionalmente frágil sem lista de origens estável, mirror interno ou bundle offline. [INF] inferência do enunciado "allow list de URLs necessárias" + requisito de first-run. Confidence: medium.
- Custo de não fazer (manter bundle): maior artefato/tempo de build/download; mas comportamento determinístico/offline. [EV] padrões gerais. Confidence: medium.
- Custo de não fazer (manter status quo ambíguo): decisão errada pode quebrar instalação offline/enterprise. [INF]. Confidence: low.

## Data & Constraints
- Tamanho/footprint: bundles Python podem ir de ~15MB (hello-world) a centenas de MB/GB com deps. [source: https://pydevtools.com/handbook/explanation/how-do-i-ship-a-python-application-to-end-users/ (2026-04-29, consultado 2026-12-10)] Confidence: medium (número sem config do alvo = não acionável para sizing).
- Integridade: verificar download por digest/assinatura pinada em canal separado; `hmac.compare_digest`; não confiar em digest publicado junto ao artefato. [source: https://github.com/ossf/python-secure-coding-guide/blob/main/08_coding_standards/pyscg-0056/README.md (consultado 2026-12-10)] Confidence: high.
- pip hash-checking: `--require-hashes` exige hashes para todas as reqs/deps e pins; `--only-binary :all:` recomendado para secure installs. [source: https://pip.pypa.io/en/stable/topics/secure-installs (v26.3.1, consultado 2026-12-10)] Confidence: high.
- uv: `uv tool install` não verifica hashes; isolamento requer `--no-config` + env `UV_*` limpo. [source: tbd guideline S1 (seção de primeira execução/best practices); claim sobre verificação suportado pelo texto de S1] Confidence: medium.
- Runtime pip install: lento, requer internet/index, risco segurança/licença/disponibilidade. [source: https://docs.omniverse.nvidia.com/kit/docs/kit-manual/107.3.1/guide/using_pip_packages.html (2025-06-30)] Confidence: high.
- Execução de binário baixado: primeiro run precisa UI de progresso; nunca terminal; tratar falha de rede/proxy. [source: tbd guideline; anki#4556 citado] Confidence: medium.

## Evidence Against the Idea
- **Offline/airgapped/quarentena corporativa**: download na 1ª execução falha sem mirror interno pré-aprovado; allowlist não elimina necessidade de obter o artefato. [EV/INF]
- **Supply-chain**: adicionar fetch em runtime amplia superfície (MITM, substituição, índice indisponível). Exige pin+hash+assinatura+fonte confiável. [EV]
- **Licenciamento/compliance**: distribuir/baixar Python redistribuível tem termos; runtime install pode ter implicações legais dependendo do produto. [NV] para alvo.
- **Determinismo/suporte**: versões flutuantes quebram reprodução; "latest" é risco. [EV]
- **UX**: primeira execução lenta/bloqueante; falhas parciais deixam estado corrompido sem transação. [EV]
- **Complexidade**: precisa cache, lock, retomada, verificação, rollback, telemetria de erro — pode custar mais que bundle. [INF]

## Gaps & Open Questions (destino único dos NCs)
- NC-1 (produto/extensão alvo): **bloqueante**. Destino: permanece `[NEEDS CLARIFICATION]` para decide; sem isso não há veredito `go`. Responsável: operador/produto.
- NC-2 (distribuição/versão/plataformas de Python): **bloqueante**. Destino: research futuro específico do produto (ou resposta do operador). Define tamanho, licença, mecanismo (embeddable, PBS, python.org, wheel). 
- NC-3 (usuário/rede/offline/allowlist): **bloqueante**. Destino: research/decisão de produto. Determina se download-on-demand é aceitável.

## Disposição provisória (formato decide)
- Item 1 — "Baixar Python on-demand na 1ª execução" (conforme proposto, sem especificação de produto): **DEFER / needs-clarification**. V=M P=M D=B I=M. Justificativa: padrão tecnicamente possível em geral, mas sem produto/plataforma/offline/integridade definidos a evidência é insuficiente para go.

## Sources
- [S1] tbd desktop-python-runtime-patterns.md, commit `f9ae733` (2026-11-09; consultado 2026-12-10): https://raw.githubusercontent.com/jlevy/tbd/f9ae73349883855df80006a287f435a04923777e/packages/tbd/docs/guidelines/desktop-python-runtime-patterns.md
- [S2] PEP 773 – A Python Installation Manager for Windows (consultado 2026-12-10): https://peps.python.org/pep-0773/
- [S3] pip Secure installs (v26.3.1, consultado 2026-12-10): https://pip.pypa.io/en/stable/topics/secure-installs
- [S4] OSSF python-secure-coding-guide pyscg-0056 (consultado 2026-12-10): https://github.com/ossf/python-secure-coding-guide/blob/main/08_coding_standards/pyscg-0056/README.md
- [S5] pydevtools "How do I ship a Python application to end users?" (2026-04-29, consultado 2026-12-10): https://pydevtools.com/handbook/explanation/how-do-i-ship-a-python-application-to-end-users/
- [S6] Omniverse Kit "Using Python pip Packages" (2025-06-30, consultado 2026-12-10): https://docs.omniverse.nvidia.com/kit/docs/kit-manual/107.3.1/guide/using_pip_packages.html
- [S7] Azalio "Why it’s so hard to create stand-alone Python apps" — **removido**: URL retornou 404 na revisão ACR (2026-12-10); a afirmação de tamanho foi re-apontada para S5.
- [S8] PyInstaller operating mode (consultado 2026-12-10): https://pyinstaller.org/en/latest/operating-mode.html

## Revisão ACR — correções (2026-12-10, append-only)
- M1: removido o ponteiro para `astral-sh/uv#3163` (issue não relacionada); claim mantido com S1.
- M2: URL Azalio retornou 404; afirmação de tamanho re-apontada para S5 e S7 marcado como removido.
- L1: PEP 773 corrigido para Status Final (Resolution 2025-04-25), verificado na fonte.
- L2: versão da documentação do pip corrigida para v26.3.1.
- L3: S1 pinado no commit `f9ae733` em vez de `HEAD`.
