# Bug test — fila de deploy em produção (serializada, saudável)

Sem mudança de código de produto neste bug: o conserto de visibilidade é a spec 226 (step de deployments no inventário). Evidência datada:

| Quando (UTC) | Observação | Result |
|---|---|---|
| 2026-12-14T15:30:16Z | SWE mergeia #943 (`0ce82324148f`); workflows de deploy em `main` SUCCESS às 15:30:19Z (webhook disparado, `curl --fail` 2xx) | dispatch provado |
| 2026-12-14T16:20:43Z | Inventário read-only (run 49333461817): 4 apps `running:healthy`; raiz de produção ainda **200** | sintoma |
| 2026-12-14T16:2xZ (sonda direta) | `Flora` (API prod) `in_progress` p/ commit `0ce82324…` desde 15:33:14Z; `Flora Web` **`queued`** desde 15:33:18Z; nada `failed` | causa: fila serializada |
| 2026-12-14T16:25:48Z | Dispatch da branch 226 (run 49334557418, SUCCESS): seção de deployments reproduz a sonda linha a linha | visibilidade provada |
| durante o ciclo | Sondas repetidas à raiz: produção 200 → (fim da fila) 302 esperado como sinal de conclusão | `[NV]` até a Web concluir |

Leitura: rebuilds Git-source no servidor são serializados (a API Rust leva a dianteira; a Web espera). Re-disparar o deploy só adiciona um item à fila. A correção estrutural dessa classe de espera é o item 2 do INBOX à Autonoma (NC-3: apps passam a puxar a imagem GHCR em vez de reconstruir) — fora do escopo deste repo/sessão.

Atualizações append-only: acrescentar linhas datadas quando `finished_at` da Web aparecer e a raiz virar 302.
| 2026-12-14T16:4xZ (sonda direta) | API prod fora da lista ativa (concluído); **Flora Web `in_progress`** commit `89a7e2f47366` desde 15:33:18Z; raiz ainda 200 durante o build | fila avançando |
| 2026-12-14T16:56Z | **Raiz de produção 302 → /login** — fila concluída (API → Web), spec 225 efetiva em produção sem redeploy manual | PASS — bug encerrado |
