# Decision - 167

Veredito: go

- **Problema [EV]**: no reconnect do WS (ex.: após `page.reload()`), a presença em DM não é ressincronizada. O evento `PresenceChanged` é best-effort e sem replay (`realtime.rs`), e o único resync REST (`getDmPresence`) ocorre em `setSelectedConversation`/`refresh` (`dms/+page.svelte:256-292`). Evento perdido na janela de reconexão ⇒ cabeçalho fica "Online" (ou "Offline") stale até a próxima ação do usuário. Manifestação observada: e2e advisory `seed-flow.e2e.ts:600` falhou em um run e passou em outro no mesmo head (#599, 47620702153 vs run PR 47620742207).
- **Classificação**: `CORREÇÃO` (bug de produto com consumidor real: usuários de DM após blip de rede).
- **Score**: impacto 3 × confiança 4 × fechamento 2 × esforço⁻¹ 5 × risco⁻¹ 5 = **600/3125** (anexos em DM ~216; BF-05/BF-06 inelegíveis sem autorização).
- **DoD**: `onDmCatchup` (disparado no open do WS para toda DM subscrita) passa a ressincronizar a presença via REST; comportamento observável: após reconectar, o header reflete o estado real do servidor sem interação do usuário. Prova: gates frontend + seed-flow local PASS + CI `e2e-browser` verde nos dois eventos do PR (a prova é estatística para um flake; mecanismo é determinístico: resync no único ponto de reconexão do cliente).
- **Rollback**: reverter merge (1 linha).
