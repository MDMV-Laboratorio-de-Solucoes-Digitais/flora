# Analyze 221 — spec → plan → tasks consistency (read-only gate)

## Coverage
| FR | Plan step | Task | Covered |
|---|---|---|---|
| FR-001 | 1 | T001 | yes |
| FR-002 | 2 | T002 | yes |
| FR-003 | 2 | T002 | yes |
| FR-004 | 3 | T003 | yes |
| FR-005 | 4 | T004 | yes |
| FR-006 | 5 | T005, T006 | yes |

## Order check
Migration (T001) → call sites (T002/T003) → probe/grants (T004) → provas (T005) → PR (T006). A leg de contrato roda migrations do zero via app — a função precisa existir antes dos testes, o que T001 garante; o ensaio flora_app precisa de T001+T004 para ser representativo.

## Ambiguities resolved here
- `created=false` retorna uuids NULL: o handler decodifica `Option<Uuid>` e só usa os ids quando created (os modelos do app já os têm; a checagem defensiva vira erro Database, nunca panic — gate proíbe unwrap).
- Timestamps: um único `p_now` para created/updated/joined/last_activity/password_updated — difere do comportamento atual só por usar o instante da chamada SQL em vez do da construção dos modelos (segundos); nenhum contrato depende disso.
- O replace incondicional **não** toca `must_change_password` — paridade literal com o UPDATE atual do recovery (a variante CAS da 214 limpa o flag; são semânticas distintas de propósitos distintos).
- Wildcard: `validate()` rejeita `*` antes de qualquer caminho wildcard (ADR-0007); `find_wildcard_admin`/`wildcard_consumed` pool-diretos ficam intocados e inalcançáveis — registrados como mortos, fora do escopo.

## Risks
- Grants em ambiente já migrado: a migration roda no startup com o pool de migração privilegiado (padrão 213/214 convergente) — ensaio cobre o caminho script→migration e migration→script via psql.
- Função plpgsql com 28 parâmetros: erro de bind vira falha alta no ensaio e na leg, nunca silenciosa.
- Probe 14 em ambiente com bypass (default) é warn-only — nenhum breakage para o pool atual.

## Verdict
Consistent. Proceed to taskstoissues (R6: `221-T001`… keys) and implementation.
