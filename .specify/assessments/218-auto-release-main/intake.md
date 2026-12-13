# Idea Intake: release automático a cada merge em main

- **Slug**: 218-auto-release-main
- **Created**: 2026-12-13
- **Source**: pasted text (voz operador)
- **Type**: improvement
- **Desvios**: rota curta (§6) — 1 eixo sequencial sem spawn (autor único: orquestrador), eixo único `capacidades-e-restrições`; define/shape compactos; decide integral. Ficou de fora: fragmento colado de transcrição sobre infra de IA (latência de fabric, saga pattern), sem vínculo discernível com a pergunta e sem diretiva embutida — registrado aqui como material não-vinculado do operador, sem virar claim nem NC (nenhum `[INJ]` encontrado).

## Idea (as captured)

> Nosso CI/CD deveria estar configurado para gerar automaticamente um release novo a cada merge no main (SemVer + cocogitto + release-pls). Isso é acompanhado de um bump também, confere? Não está assim?

## Restated

A pergunta afirma um desenho esperado — release novo automático (com bump de versão) a cada merge em `main`, via SemVer + cocogitto ou release-please — e pede a confirmação de que ele existe. A forma interrogativa carrega duas coisas: (a) uma pergunta factual sobre o estado atual; (b) uma proposta de automação, caso não exista.

## Origin & Context

- **Raised by**: operador (SWE), em ciclo de assess completo disparado por colagem do prompt v1.2
- **Trigger**: sequência recente de atos manuais de release — promoção `dev→main` (#886) mesclada pelo SWE e bump `0.39.0→0.40.0` em PR próprio (#895, por decisão Q3 anterior); nenhuma tag existe ainda no repo

## First-Glance Unknowns

- [NEEDS CLARIFICATION: NC-1 — a automação total (tag/release sem ato humano a cada merge) é desejada a ponto de emendar a governança atual, que reserva releases/tags ao ato humano/SE?]
- [NEEDS CLARIFICATION: NC-2 — existe/provê-se credencial de bot (GitHub App/PAT) capaz de disparar o pipeline de tag, ou o desenho deve evitar auto-tag por construção?]
- [NEEDS CLARIFICATION: NC-3 — qual a granularidade SemVer pretendida por merge em main (lote de promoção = 1 release) e qual a fonte de versão (workspace Cargo única)?]
