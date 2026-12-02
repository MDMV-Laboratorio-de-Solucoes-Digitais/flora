# Spec — 143: Respostas de thread visíveis após exclusão do pai

## Contexto

`delete_message` faz soft-delete apenas da mensagem-alvo; respostas de thread continuam ativas e são retornadas pela API, mas o frontend só as renderiza dentro do card do pai. Quando o pai é excluído (pela UI ou por evento `MessageDeleted`), as respostas desaparecem da tela sem terem sido excluídas.

## Requisitos Funcionais

- **FR-001 (`T001`)**: novo helper puro `partitionThreadMessages(messages) -> { roots, repliesByParent, orphanReplies }` em `apps/frontend/src/lib/utils/threadMessages.ts`; `orphanReplies` = mensagens com `threadId` cujo pai não está no conjunto recebido.
- **FR-002 (`T001`)**: `ChatLayout.svelte` deriva o particionamento com `$derived`, usa `roots` no laço principal e `repliesByParent` nas threads; quando houver `orphanReplies`, renderiza uma seção rotulada (“Respostas a mensagens excluídas”, com dica neutra de que a original não está disponível no histórico - o conjunto também cobre pai fora da janela de 100 mensagens) mostrando autor, horário, selo `editada` e conteúdo das respostas, preservando o estilo do chat.
- **FR-003 (`T001`)**: a seção é acessível (`section` com `aria-label`/heading, sem controles interativos novos), o estado vazio não renderiza nada, e a auditoria axe de `/channels` continua sem achados.
- **FR-004 (`T002`)**: cobertura Vitest `server` do helper (raízes, mapa, órfãs, vazio, raiz sem resposta, órfã sem raiz) e sonda de navegador: postar pai + resposta, excluir o pai, confirmar que a resposta continua visível na seção de órfãs, com captura.
- **FR-005 (`T003`)**: corrigir o drift documental do ciclo 141 (`evidence.md`/`converge.md`: 110 → 111 testes; `plan.md`: `#message-action-<id>` → `#message-edit-btn-<id>`/`#message-delete-btn-<id>`), sem reescrever histórico.

## Não-objetivos

- Cascata de exclusão no backend, bloqueio `409` para pai com respostas, controles de edição/exclusão nas respostas, mudanças de contrato HTTP/migrations.
