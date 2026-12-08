# Research - 176

## Evidência herdada (Fase A e fontes)

- Path filter em workflow required deixa o contexto `pending` para sempre; em job **não required**, pular é seguro (o check advisory ausente não bloqueia merge).
- `dorny/paths-filter@v4` suporta `pull_request`, `push` e `merge_group` (base do merge group).
- Ações de terceiros devem ser pinadas; o repo hoje usa tags (consistente, dívida registrada).

## Decisão

- `changes` sempre roda (checkout + filtro), com dois outputs: `ui` (qualquer coisa que possa afetar o smoke de browser) e `deps` (manifestos/lockfile/supply-chain).
- `e2e-browser`: só quando `ui == 'true'`; cache Bun e `--frozen-lockfile`.
- `supply-chain-vet`: só quando `deps == 'true'`.
- Nenhum job required ganha `needs`/`if`.

## Riscos

- Filtro mal calibrado pode pular e2e num PR que o afetaria: o conjunto `ui` inclui todo código Rust e frontend, então só docs/specs pulam; o can��rio docs-only é verificável no próximo PR documental.
- `dorny` é ação externa: se falhar, os jobs condicionados rodam? `needs` com job falho pula os dependentes; e2e/vet são advisory, então o pior caso é perder sinal advisory temporariamente, nunca travar merge.
