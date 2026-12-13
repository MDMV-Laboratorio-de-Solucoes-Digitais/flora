# Define — 221 bootstrap FORCE-safe

## Inputs used
intake.md · research.md (leitura completa dos 3 caminhos) · specs 213/214 (padrão secdef)

## Problem statement

A superfície pré-tenant de instalação e recovery executa SQL direto pelo pool assumindo bypass de RLS: sob o pool `flora_app` com FORCE RLS, `POST /bootstrap` é negado pelo WITH CHECK (inclusive por circularidade user↔membership), `GET /bootstrap/status` passa a mentir "available" para sempre, e o overwrite de senha de recovery do startup vira no-op silencioso a cada boot — ou seja, o flip RLS quebraria exatamente os caminhos de emergência e de primeira instalação.

## Affected users & stakeholders
- Operador instalando/recuperando uma instância (bootstrap one-shot; recovery via env).
- Tela de login (sinal `available` do status).
- O flip RLS (ato do SWE): pré-requisito de código para não quebrar os caminhos acima.

## Evidence of problem (research)
- Tx pool-direto + inserts nas 6 tabelas (bootstrap.rs:324-346) `[EV-local]`.
- Policies organizations/users FORCE com WITH CHECK incompatível `[EV-local]` (migration 20261206).
- UPDATE users pool-direto no startup (config/bootstrap.rs:187) com retorno silencioso `[EV-local]`.

## Goals
- Os 3 caminhos executam corretamente sob `flora_app`+FORCE sem GUC, mantendo atomicidade (lock+guard+inserts), respostas HTTP e semântica de recovery.
- Padrão único: funções SECURITY DEFINER de `flora_secdef` (213/214), probe e grants atualizados nas duas superfícies.
- Contratos existentes verdes sem mudar contagens (leg bootstrap 13).

## Non-Goals
- Mudar o desenho do TenantTx/rls.rs ou reescrever outros repositórios.
- Ressuscitar o wildcard expirado (ADR-0007) ou tocar seus caminhos mortos.
- Executar o flip (ato do SWE) ou alterar envs do Coolify.

## Success metrics
- Ensaio sob `flora_app` em PG descartável: count, bootstrap (1ª vez cria; 2ª não) e replace incondicional funcionam sem GUC.
- Leg DB bootstrap 13/13; oráculo 170; clippy/test workspace verdes.
- Probe de startup exigindo 14 funções secdef.

## Cost of inaction
O flip fica bloqueado ou quebra instalação/recovery em silêncio — custo concentrado no pior momento (primeira instalação e emergência).

## Constraints
- Atomicidade do bootstrap preservada (advisory lock dentro da função transacional).
- Hash de senha calculado no app; SQL recebe só o hash.
- Grants/ownership nas duas superfícies (migration guarded + script autoritativo), convergência por qualquer ordem de execução.
- Um arquivo por commit; migrations append-only.

## "Pronto parece"
Bootstrapar, status e recovery funcionam identicamente sob pool bypass (hoje) e sob `flora_app` (pós-flip), provado por ensaio executado. NC-1 fora (wildcard morto); NC-2 resolvida (probe vira 14 sem tocar pisos).
