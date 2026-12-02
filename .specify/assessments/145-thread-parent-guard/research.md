# Research - 145: Validação do pai de thread

- Pesquisa externa: não executada; regra é local e determinística.
- Alternativas: (1) confiar só na FK — insuficiente (global, sem org/canal); (2) trigger no banco — mais peças e sem mensagem de validação; (3) **validar no handler dentro da mesma tenant tx** antes do insert — fail-closed, erro 422 claro, coberto por contratos. Escolhida.
