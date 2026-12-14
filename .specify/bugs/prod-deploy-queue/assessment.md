# Bug assessment — deploy de produção não reflete a spec 225 (fila do servidor)

## Current behavior (observed)

- `[EV]` 2026-12-14T15:30:16Z: SWE mergeou a promoção #943 (spec 225 em `main`, merge `0ce82324148f`); às 15:30:19Z os workflows `Build & Deploy Flora Web/API — Production` concluíram **SUCCESS** (build GHCR + webhook Coolify com `curl --fail`).
- `[EV]` Sondas repetidas depois disso: `https://flora.mdmv.qzz.io/` segue **200** (landing), enquanto `https://flora-staging-web.mdmv.qzz.io/` responde **302 → /login** (spec 225 viva em staging, mesmo padrão de workflow).
- `[EV]` Sonda direta read-only à API do Coolify (2026-12-14T16:2xZ, campos estruturais): deploy da API de produção para o commit `0ce82324…` consta **`in_progress` desde 15:33:14Z** (rebuild Git-source no servidor); deploy da Web de produção consta **`queued` desde 15:33:18Z**, atrás dele; novos pushes de dev também enfileiram (`queued`). Nada consta `failed`. Os 4 apps estão `running:healthy` (inventário 49333461817, 16:20:43Z).
- Workflows de deploy conferidos simétricos (prod × staging só diferem em branch/tag/secret) — sem defeito de lógica no repo.

## Expected behavior

Após o merge em `main` e o disparo dos webhooks, a raiz de produção passa a **302 → /login** quando o deploy da Web concluir no servidor — sem intervenção manual, apenas aguardando a fila (rebuilds Git-source serializados; builds Rust no servidor historicamente de 30–50 min).

## Preserved (declarado antes de qualquer fix)

- Nenhum redeploy manual disparado por esta sessão: re-disparar agora criaria deploy duplicado na fila e disputaria o mesmo servidor (o item 1 do INBOX à Autonoma deve ser lido com esta evidência — primeiro aguardar/espiar a fila).
- Nenhum workflow de deploy alterado por este bug; a spec 226 adiciona apenas visibilidade (step read-only no inventário).
- O sinal de conclusão permanece observável: `finished_at` preenchido + raiz 302.

## Diagnosis

Causa: **fila serializada de rebuilds Git-source no servidor do Coolify** (API Rust em andamento bloqueia a Web em `queued`). Não é defeito de código nem de workflow; é falta de visibilidade operacional (o GitHub prova o disparo do webhook, não a conclusão no servidor) — lacuna que a spec 226 fecha no inventário.
