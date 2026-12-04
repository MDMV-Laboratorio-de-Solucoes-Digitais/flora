# Checklist - 150: Editar e excluir DMs do próprio autor

## Completude

- [x] FR-001..FR-006 mapeados em user stories, tarefas e verificações (ver `analyze.md`).
- [x] Os dois endpoints (`PATCH` e `DELETE`) estão especificados com status `200`/`204`, `403`, `404` e `422`.
- [x] A ordem de checagem (participante → mensagem na conversa/org → autor) está explícita.
- [x] Os 5 contratos DB nomeados cobrem edição, exclusão, não-autor, não-participante e mensagem fora da conversa.
- [x] A UI de ações do autor, edição inline, confirmação de exclusão e selo "editada" está descrita.
- [x] O passo e2e de enviar → editar → selo → excluir está descrito.

## Clareza

- [x] "Editar" é definido como substituição do `content` aparado com atualização de `updated_at`, não como criação de nova mensagem.
- [x] "Excluir" é definido como remoção física da linha, não soft delete nem tombstone.
- [x] "Mensagem fora da conversa" é distinguida de "não-participante" (`404` versus `403`).
- [x] O limite 1..10000 é contado em caracteres, após `trim`, e o valor 10000 é aceito.
- [x] O selo "editada" é derivado de `updated_at != created_at`, sem novo campo de API.
- [x] A limpeza de estado ao trocar de conversa está explicitada.

## Consistência

- [x] A spec está alinhada ao concept (PATCH/DELETE in-place, exclusão física) e à decision (go, `IMPLEMENTACAO`, 384/3125).
- [x] O plan referencia os mesmos arquivos, métodos e linhas do research.
- [x] O plan não altera o trait `DmRepository` nem cria migration.
- [x] O piso `dms 11` e o total `112` aparecem de forma idêntica em plan, tasks, roadmap e analyze.
- [x] As chaves i18n reutilizadas existem em `pt-BR.ts`; nenhuma chave nova é exigida.

## Testabilidade

- [x] `PATCH`/`DELETE` são verificáveis por contrato DB com fixtures isoladas e sem depender da UI.
- [x] `403`, `404` e `422` são distinguíveis por status e por ausência de mutação.
- [x] `updated_at > created_at` é observável na resposta do `PATCH`.
- [x] A remoção é observável por listagem e por `COUNT(*)` da linha.
- [x] O e2e localiza o composer, o article, os botões e o selo por labels acessíveis.
- [x] A limpeza determinística de `dm_messages`/`dm_conversations` já existe e é reutilizada.

## Escopo e operação

- [x] Nenhuma migration, mudança de schema, realtime, anexo, não lido, DM de grupo ou RBAC está no escopo.
- [x] O rollback é revert do merge em `dev`, sem dados a migrar.
- [x] Evidência de execução será anexada em `.specify/validations/150-dm-edit-delete/evidence.md` por T006.
- [x] O validate permanece como esqueleto pendente até T006.
- [x] A release é `0.26.6 -> 0.27.0` (minor), com changelog `feat(dms)`.
- [x] O ACR do ciclo será aberto/registrado em T007.
