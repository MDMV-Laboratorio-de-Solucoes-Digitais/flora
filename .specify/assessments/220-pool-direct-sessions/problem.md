# Define — 220 pool-direct sessions

## Inputs used
intake.md · research.md (censo completo `[EV-local]`) · specs 193/214 (padrão secdef/TenantTx)

## Problem statement

A superfície de `SessionRepository`/`SessionService` expõe seis operações sobre a tabela `sessions` executadas direto pelo pool, sem GUC de tenant nem SECURITY DEFINER — exatamente a categoria de acesso que o ensaio da spec 214 provou falhar sob FORCE RLS. Nenhuma delas tem consumidor vivo (censo: zero chamadores em produção; um único uso em teste), mas a API pública do trait as apresenta como prontas: o primeiro wiring futuro pós-flip nasceria silenciosamente quebrado (UPDATE de 0 linhas, revogação no-op, leitura vazia) em vez de falhar na compilação.

## Affected users & stakeholders
- Manutenção futura: quem girar o flip `flora_app` ou reutilizar um desses métodos.
- Contrato DB de auth: a única asserção consumidora (`find_active_by_user_id` no teste de rotação) precisa continuar provando a mesma semântica.
- Operador: nenhum efeito em runtime hoje (pool bypass + caminhos mortos).

## Evidence of problem (research)
- Censo completo com contagens por método — `[EV-local]` (research.md).
- Precedente provado: password-login/revoke falhavam sob FORCE com o mesmo padrão pool-direct (spec 214, FR-008/009) — `[EV]` histórico registrado.

## Goals
- Zero método pool-direct sem GUC/secdef na superfície de sessões: remover os mortos.
- Caminhos vivos (create/find_by_jti/revoke*/except_jti/_in_tx) byte-intocados em comportamento.
- A prova de rotação do contrato auth continua existindo com a mesma força (piso inalterado).

## Non-Goals
- Endurecer métodos mortos via secdef (machinery sem consumidor).
- Implementar janitor de sessões expiradas ou touch de atividade (features futuras, redesenhar quando houver consumidor).
- Tocar outras tabelas/repositórios, o probe de 11 funções, migrations ou pisos.

## Success metrics
- `grep` workspace: nenhum dos 6 métodos existe (trait/impl/service); `cargo test --workspace` (não-DB) verde; leg DB de auth verde com a asserção reescrita.
- Oráculo PASS com 170 pisos intactos; clippy pedantic limpo (módulos editados).
- Nenhum handler muda de comportamento observável.

## Cost of inaction
O resíduo sobrevive ao flip como armadilha silenciosa; cada leitura futura de ACR redescobre o mesmo achado (já ocorreu em 214 e 217) sem fechamento.

## Constraints
- Piso de contratos: contagem de testes inalterada (remoção de métodos ≠ remoção de testes).
- Comportamento preservado declarado: logout (revoke_session), change-password (except_jti + CAS), rbac revoke (_in_tx), create/find_by_jti — todos intocados.
- Um arquivo por commit; migrations intocadas.

## "Pronto parece"
A superfície de sessões só expõe operações que funcionam sob FORCE RLS; o que não tinha consumidor não existe mais; o contrato de rotação continua verde provando "exatamente uma sessão ativa" por query direta no teste. NC-1/NC-2 herdadas do research: respondidas `[EV-local]`.
