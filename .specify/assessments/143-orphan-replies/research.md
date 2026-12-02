# Research — 143: Respostas de thread visíveis após exclusão do pai

- **Pesquisa externa (Bloco 4a)**: não executada — a decisão é local e o comportamento já está definido pelo modelo de dados existente (`thread_id` + soft-delete).
- **Opções comparadas**:
  1. **Cascata no backend** (soft-delete das respostas junto com o pai): muda a semântica de dados, exige migration nenhuma mas altera API/contrato e apaga conteúdo que talvez o autor não quisesse apagar. Rejeitada neste ciclo.
  2. **Bloquear a exclusão enquanto houver respostas** (409): muda o contrato HTTP e a UX de forma mais intrusiva; fica como decisão de produto futura.
  3. **Renderizar as respostas órfãs no frontend** (seção dedicada quando o pai não está no store): preserva o histórico, não muda dados nem contrato, e cobre também o caso realtime. **Escolhida**.
- **Padrões reaproveitados**: helpers puros testados em Vitest `server` (padrão dos ciclos 139–141), `$derived` para derivar o particionamento, `role`/`aria-label` para a nova seção.
