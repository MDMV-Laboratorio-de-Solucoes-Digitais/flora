# Define — 222 purge↔DB consistency

## Inputs used
intake.md · research.md (censo `[EV-local]`) · spec 134 (padrão delete vivo) · spec 220 (doutrina remoção)

## Problem statement

A superfície de arquivos expõe três operações de deleção/purge fora do caminho vivo: uma apaga linhas deixando bytes órfãos para sempre no storage, outra remove o blob antes do UPDATE de metadata (com erro engolido), e outra "restaura" uma linha cujo blob já não existe. Nenhuma tem chamador, mas a API pública as apresenta como prontas — o primeiro uso futuro (p.ex. um janitor de retenção) herdaria inconsistência DB↔storage silenciosa, e sob FORCE RLS o purge pool-direto ainda afetaria zero linhas.

## Affected users & stakeholders
- Manutenção futura (janitor/retenção, restore de arquivos).
- Operador: vazamento silencioso de storage se o purge morto for ligado como está.
- Nenhum usuário atual (caminhos sem chamador).

## Evidence of problem (research)
- `purge_old` DELETE sem tocar blobs (file_repository.rs:349-356) `[EV-local]`.
- `delete_file` blob-antes-de-UPDATE com `let _ =` (file_service.rs:576-583) `[EV-local]`.
- `restore_file` sem blob correspondente (file_service.rs:624-628 + delete pós-commit do caminho vivo) `[EV-local]`.
- Zero chamadores dos três em api/core/testes `[EV-local]`.

## Goals
- Nenhuma operação pública de arquivo pode deixar DB e storage inconsistentes: remover os três caminhos mortos/inconsistentes.
- O DELETE vivo (in_tx + blob pós-commit) permanece byte-intocado em comportamento.
- O desenho do futuro janitor fica explícito: capturar paths → deletar linhas FORCE-safe → remover blobs pós-commit.

## Non-Goals
- Implementar o janitor de retenção/agendamento (sem consumidor nomeado).
- Criar rota de restore de arquivos.
- Tocar tasks/messages (seus purges têm consumidores próprios) ou o schema.

## Success metrics
- Grep workspace: `purge_old_files`, `restore_file` (arquivos), service `delete_file` e os métodos trait correspondentes fora de `*.rs` — exceto homônimos de outros domínios.
- Workspace clippy/test verdes; leg DB de arquivos verde; oráculo 170.

## Cost of inaction
O resíduo continua listado como aberto a cada auditoria e vira bug silencioso na primeira ligação futura.

## Constraints
- Comportamento preservado: DELETE HTTP, quotas, restore de canais (outro domínio) intocados.
- Pisos inalterados; um arquivo por commit.

## "Pronto parece"
A única deleção pública de arquivos é a viva e correta; purge/restore só renascerão com consumidor e desenho FORCE-safe. NC-1/NC-2 respondidas no research.
