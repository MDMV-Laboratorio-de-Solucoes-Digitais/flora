# Canário 177 (rodada 2) — somente documentação

Arquivo temporário para validar a seletividade do job `changes` após a correção
`predicate-quantifier: 'some-with-excludes'` (política v2).

Esperado: `shared=false`, `unknown=false`, jobs advisory (`e2e-browser` e
`supply-chain-vet`) pulados; os quatro required checks verdes.

Referências: https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/689
e https://docs.github.com/en/actions/writing-workflows/workflow-syntax-for-github-actions#jobsjob_idif
