# Converge 218 — release prep automático no merge em main (append-only)

- Implementação fiel ao spec/plan sem mudar FR: workflow novo + `cog.toml`; nenhum workflow existente, check requerido, piso ou `release.yml` tocado.
- Correção pós-simulação (2026-12-13): a saída de `cog bump --auto --dry-run` é prefixada (`v0.40.0` `[EV]`), então o passo normaliza com `sed 's/^v//'` para gravar a versão pura — sem isso o summary mostraria `vv0.40.0`.
- Correção de experimento registrada: a primeira simulação com-tag falhou (`SUGGESTED=v0.1.0`, `check` cego) porque a tag temporária estava num commit de `main` não-ancestral do HEAD `dev` — o cog só enxerga tags alcançáveis do HEAD `[EV]`. A simulação refeita no cenário real (worktree em `github/main`, tag leve e anotada) passou nos dois formatos. Nenhuma mudança de desenho decorreu: em produção o workflow roda na `main` e as tags vivem na `main`.
- Comportamento preservado declarado: zero push/tag/release pelo workflow; liberação continua ato humano via tag no pipeline existente; Tier 4 intacto.
- Pendente nesta data: CI remoto no head exato do PR e ACR independente (tríade).
