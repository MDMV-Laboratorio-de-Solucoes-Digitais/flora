# Problem - 150: Editar e excluir DMs do próprio autor

- **Slug**: `150-dm-edit-delete` · **Criado**: 2026-12-03

## Usuários e stakeholders

- **Primário**: autor de uma mensagem direta 1:1 que precisa corrigir um erro, remover informação Sensível enviada por engano ou retirar uma mensagem obsoleta.
- **Secundário**: par da conversa, que precisa ver o conteúdo corrigido e não reencontrar a mensagem removida; suporte e segurança, que respondem por relatos de exposição acidental e por pedidos de remoção.
- **Terciário**: time de plataforma, responsável por manter tenancy, contratos e pisos de gate em lockstep.

## Dor

DMs 1:1 são enviadas e ficam imutáveis. Se o autor erra um nome, envia a mensagem para a conversa correta mas com o conteúdo errado, ou compartilha um dado que não deveria, não há edição nem exclusão pela API ou pela UI. O par continua vendo o texto original e o autor não tem como corrigir o histórico.

Efeitos:

- **erro permanente**: uma mensagem com typo ou informação desatualizada não pode ser corrigida sem enviar outra mensagem e deixar a errada no histórico;
- **exposição involuntária**: conteúdo sensível enviado por engano permanece visível ao par indefinidamente;
- **inconsistência de produto**: mensagens de canal já têm edição/exclusão com selo "editada", mas DMs — o canal mais privado — não têm;
- **suporte reativo**: pedidos de remoção de DM só podem ser atendidos por intervenção manual no banco.

## Baseline

- `flora-api/src/routes/dms.rs:228-235`: router registra apenas `GET /{conversation_id}/messages` e `POST /{conversation_id}/messages`; não há `PATCH`/`DELETE` com `{message_id}`.
- `flora-api/src/routes/dms.rs:387-430`: `post_message` é o único caminho de escrita; não há handler de atualização ou exclusão.
- `flora-core/src/repositories/dm_repository.rs:32-207`: não há `find_message`, `update_message` ou `delete_message`.
- `flora-core/src/migrations/sql/20261202000001_dm_conversations.sql:22-31`: o schema já suporta a operação (`content` 1..10000 e `updated_at`), mas não há coluna de exclusão lógica.
- `apps/frontend/src/lib/api/dms.ts:96-126`: o cliente só lista, abre, lê e envia.
- `apps/frontend/src/routes/(app)/dms/+page.svelte:325-332`: cada mensagem é um `<article>` sem ações; o selo "editada" existe apenas no chat de canais.
- `flora-tests/src/contract/dms.rs:264-524`: os 6 contratos atuais cobrem criação, escopo, envio/listagem, rejeições e não-participante; nenhum cobre mutação de mensagem.
- Nenhum passo e2e edita ou exclui DM; o smoke cobre envio e rascunho.

## Custo da inação

- erros e conteúdo sensível permanecem visíveis ao par, sem caminho de correção;
- o módulo P0 de DMs fica atrás do chat de canais em capacidades básicas de gestão de mensagem;
- pedidos de remoção viram operação manual de banco, sem trilha de autorização;
- a superfície de mutação continua sem contratos, então qualquer implementação futura entra sem rede de segurança.

## Métricas de sucesso

- o autor edita uma DM própria e o novo conteúdo (aparado) aparece para os dois participantes, com `updated_at` posterior e selo "editada";
- o autor exclui uma DM própria e ela deixa de aparecer na conversa e em nova consulta;
- não-autor participante recebe `403`; não-participante recebe `403`; mensagem fora da conversa do path recebe `404`; nenhuma dessas rotas altera dados;
- conteúdo vazio/só espaços ou acima de 10000 caracteres recebe `422` e a mensagem original permanece;
- 5 contratos DB novos fecham o piso `dms 11` e o total `112`; e2e cobre enviar → editar → selo → excluir;
- zero migration, zero realtime e zero mudança de schema.

## Não-objetivos

- realtime/WebSocket, contagem ou estado de não lidos, anexos e DMs em grupo;
- soft delete, tombstone, histórico de versões ou restauração de mensagem excluída;
- janela de edição, limite de edições ou moderação administrativa;
- exclusão "para mim" versus "para todos", denúncia de mensagem ou bloqueio de usuário;
- alterar o contrato de listagem/criação de conversas, o schema ou o RBAC;
- redesenhar a tela de DMs, o composer ou a navegação.
