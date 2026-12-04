# Problem - 151: Contagem de não lidos em DMs

- **Slug**: `151-dm-unread` · **Criado**: 2026-12-03

## Usuários e stakeholders

- **Primário**: membro que participa de DMs 1:1 e precisa saber, ao abrir `/dms`, quais conversas têm mensagens novas do par sem precisar abrir uma a uma.
- **Secundário**: o par da conversa, que espera que a mensagem enviada seja percebida; suporte, que recebe relatos de "não vi a mensagem".
- **Terciário**: time de plataforma, responsável por migration, tenancy, contratos e pisos de gate em lockstep.

## Dor

A lista de DMs hoje mostra apenas o par, a prévia e o horário da última mensagem. Não há estado de leitura nem contagem: uma conversa com dez mensagens novas do par é visualmente idêntica a uma conversa já lida, e não existe ação para "marcar como lida". O usuário precisa abrir cada conversa e comparar o histórico para descobrir o que é novo.

Efeitos:

- **mensagens perdidas**: uma DM nova do par não se distingue na lista e pode passar despercebida por dias;
- **inconsistência de produto**: notificações já têm estado lido/não lido e contador; DMs — o canal mais privado — não têm;
- **trabalho manual**: o usuário abre conversas por tentativa e erro, sem conseguir "zerar" o estado ao terminar de ler;
- **base frágil**: qualquer cálculo de não lidas feito só no cliente não persiste entre dispositivos e não tem autoridade.

## Baseline

- `flora-core/src/migrations/sql/20261202000001_dm_conversations.sql:5-19`: `dm_conversations` não tem coluna de última leitura por participante.
- `flora-core/src/repositories/dm_repository.rs:96-136`: `list_for_user_in_tx` devolve prévia/última mensagem, mas nenhuma contagem de não lidas.
- `flora-core/src/models/dm.rs:32-48`: `DmConversationSummary` não tem `unread_count`; `DmConversation` (`:14-30`) não tem campos de leitura.
- `flora-api/src/routes/dms.rs:60-73`: `DmConversationSummaryResponse` não expõe `unread_count`; o router (`:235-249`) não tem rota `read`.
- `apps/frontend/src/lib/api/dms.ts:32-40,96-99`: `DmConversation` e `listDms` ignoram não lidas; não há `markDmRead`.
- `apps/frontend/src/routes/(app)/dms/+page.svelte:379-408`: a lista não renderiza selo; `selectConversation` (`:246-253`) apenas troca a conversa e carrega mensagens.
- `flora-tests/src/contract/dms.rs`: os 11 contratos atuais cobrem criação, listagem, envio, validação e edição/exclusão; nenhum cobre leitura ou contagem.
- Nenhum passo e2e observa selo de não lidas ou marcação de leitura.

## Custo da inação

- mensagens do par continuam invisíveis na lista até abertura manual;
- o módulo P0 de DMs fica atrás de notificações em um sinal básico de atenção;
- qualquer implementação futura de unread entra sem migration, sem contrato e sem piso, aumentando o retrabalho;
- a ausência de estado de leitura impede evoluções naturais (recibos, badge no menu, e-mail de resumo) sem uma base definida.

## Métricas de sucesso

- `GET /api/v1/dms` devolve `unread_count = N` quando o par enviou N mensagens depois da última leitura do ator, e `0` quando não há mensagens do par, quando só o ator enviou ou quando a conversa foi marcada como lida;
- mensagens do próprio ator nunca incrementam `unread_count`;
- `last_read_at` nulo faz todas as mensagens do par contarem como não lidas; conversa sem mensagens devolve `0`;
- `POST /api/v1/dms/{id}/read` devolve `204`, zera apenas a contagem do ator e é idempotente; o par mantém a contagem própria;
- não-participante da mesma organização recebe `403`; conversa de outra organização ou inexistente recebe `404`; nenhuma dessas chamadas altera estado;
- 6 contratos DB novos fecham o piso `dms 17` e o total `118`; o e2e observa selo `1`, clique na conversa e selo ausente após reload;
- a migration preenche as conversas existentes com `NOW()` e não deixa o histórico inteiro como não lido.

## Não-objetivos

- realtime/WebSocket, badge no menu de navegação ou notificação push/e-mail;
- recibos de leitura visíveis ao par ("visto por"), "digitando…" ou presença;
- contagem por mensagem, mute/silenciar conversa, arquivamento ou ordenação por não lidas;
- DMs em grupo, anexos ou threads;
- alterar RBAC, o contrato de criação de conversa ou o contrato de mensagens;
- redesenhar a tela de DMs além do selo na lista.
