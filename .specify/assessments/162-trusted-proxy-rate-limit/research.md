# Research - 162

- Algoritmo padrão de cadeia XFF: cada proxy confiável anexa o IP do seu peer à direita; o cliente real é o entry anexado pelo proxy confiável mais próximo do cliente. Com `h` proxies confiáveis contando o peer imediato, o cliente está em `entries[len - h]`; entries à esquerda são alegações não confiáveis. Referência conceitual: MDN X-Forwarded-For (cadeia append-only declarada pelo cliente) e prática de `trust proxy` (Express/Axum `ConnectInfo`): sem confiança configurada, header não é autoridade.
- Peer TCP real exige `ConnectInfo` no Axum 0.8 (`into_make_service_with_connect_info`); hoje `axum::serve` não o injeta (`flora-api/src/main.rs:49`).
- Pesquisa externa não executada além dessa âncora: nenhuma decisão do Bloco 5 dependia de fontes adicionais (comportamento determinado pelo código do ALVO).
