# Canário 177 — somente documentação

Arquivo temporário usado para observar a seletividade dos jobs advisory do CI.
Nenhuma mudança de runtime, dependência ou workflow: apenas um documento novo.

Esperado: `docs=true`; `ui`, `deps`, `shared` e `unknown` falsos; jobs advisory
(`e2e-browser`, `supply-chain-vet`) pulados; os quatro required checks verdes.

Referências: https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/689
e https://docs.github.com/en/actions/writing-workflows/workflow-syntax-for-github-actions#jobsjob_idif
