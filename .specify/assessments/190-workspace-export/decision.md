# Decision — 190 workspace export

**Veredito: go** (escopo backend-only v1 conforme shape.md; SDD completo a seguir).

- Impacto: fecha o item import/export do P1 no lado export com consumidor executável (API), reusando perímetro e padrões provados do export de tarefas.
- Risco: montagem em memória — aceito e documentado para o alvo Seed; sem mudança de schema, sem bump de dependência, sem superfície nova além de um GET.
- Alternativas rejeitadas: OrgAdmin-only (inconsistente com o precedente e sem ganho — membro já lê tudo); ZIP com bytes (escopo/risco de storage para a v1); streaming (prematuro sem evidência de escala).
