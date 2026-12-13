# Analyze 220 — spec → plan → tasks consistency (read-only gate)

## Coverage
| FR | Plan step | Task | Covered |
|---|---|---|---|
| FR-001 | 1 | T001 | yes |
| FR-002 | 2 | T001 | yes |
| FR-003 | 3 | T001 | yes |
| FR-004 | 4 | T002 | yes |
| FR-005 | 5 | T003 | yes |

Assess items 1–3 (ADOPT) → T001/T002; item 4 (AVOID secdef) e item 5 (DEFER janitor/touch) fora por desenho.

## Order check
Remoções core (T001) → asserção de teste (T002) → provas compilador+DB (T003) → PR (T004). T002 depende de T001 só conceitualmente; a compilação de T001 sem T002 quebra o crate de testes — por isso T003 roda depois dos dois, e o compilador é a prova A2.

## Ambiguities resolved here
- A asserção reescrita usa o pool do estado de teste (bypass, superuser) — o teste roda no ambiente de contrato existente; a query direta espelha o predicado removido (`user_id AND is_active AND expires_at > NOW()`), preservando a força probatória.
- `revoke_for_user_and_organization_in_tx` é método inerente (não-trait) em uso vivo no rbac.rs — permanece; o nome removido é só a variante pool do trait.
- Nomes removidos podem aparecer em doc-comments de outros itens (ex.: menções históricas em `.specify/specs/docs` são história e não se reescrevem; links rustdoc em código vivo serão pegos pelo clippy/doc build se existirem).

## Risks
- Chamador oculto via macro/re-export: mitigado por `--all-targets` (compilador/testes são o censo final, A2).
- A leg DB local exige PG18 descartável na porta 55432 (padrão estabelecido); sem ele, o passo vira `[NV]` honesto na evidência, nunca verde presumido.

## Verdict
Consistent. Proceed to taskstoissues (R6: `220-T001`… keys) and implementation.
