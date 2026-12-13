# Converge 218 — release prep automático no merge em main (append-only)

- Implementação fiel ao spec/plan sem mudar FR: workflow novo + `cog.toml`; nenhum workflow existente, check requerido, piso ou `release.yml` tocado.
- Correção pós-simulação (2026-12-13): a saída de `cog bump --auto --dry-run` é prefixada (`v0.40.0` `[EV]`), então o passo normaliza com `sed 's/^v//'` para gravar a versão pura — sem isso o summary mostraria `vv0.40.0`.
- Correção de experimento registrada: a primeira simulação com-tag falhou (`SUGGESTED=v0.1.0`, `check` cego) porque a tag temporária estava num commit de `main` não-ancestral do HEAD `dev` — o cog só enxerga tags alcançáveis do HEAD `[EV]`. A simulação refeita no cenário real (worktree em `github/main`, tag leve e anotada) passou nos dois formatos. Nenhuma mudança de desenho decorreu: em produção o workflow roda na `main` e as tags vivem na `main`.
- Comportamento preservado declarado: zero push/tag/release pelo workflow; liberação continua ato humano via tag no pipeline existente; Tier 4 intacto.
- Pendente nesta data: CI remoto no head exato do PR e ACR independente (tríade).

## Correção pós-ACR r1 (2026-12-13, append-only)

A ACR r1 devolveu INCORRECT com 1 HIGH + 3 MEDIUM verificados localmente antes da correção:
- **H1 (instalação)**: `taiki-e/install-action` no SHA pinado não tem manifest do cocogitto (404 `[EV]`); o passo cairia no primeiro dispatch. Substituído por download pinado por URL do asset oficial 7.0.0 + `sha256sum -c` (asset `e03938ff…59bb` `[EV]`) — mesma garantia FR-002 (pinado, checksummed, sem fallback) por outro mecanismo; FR-002 do spec marcada como substituída no mecanismo.
- **M1 (batch sem releasable)**: range vazio faz `cog bump --auto --dry-run` imprimir prosa com rc=0 `[EV]`; a derivação agora só aceita candidato casando `^v?X.Y.Z$` e maior que a última tag, senão registra o modo "no releasable commits since…" com sugerida = versão Cargo.
- **M2 (comparação de versões)**: última tag passa a ser a alcançável do HEAD (`git describe --match 'vX.Y.Z'`), com comparação explícita tag×Cargo (eq/lt/bootstrap) e ramo de anomalia (tag > Cargo) que falha o run no passo final nomeado.
- **M3/L1 (opacidade e verde falso)**: stderr do cog preservado em arquivos do artefato (nada de `/dev/null`); o passo de derivação sempre escreve summary+outputs; upload com `if: ${{ !cancelled() }}`; passo final falha com `::error::` nomeando check/invalid — o artefato sobe antes do vermelho.
- **L2**: job restrito a `refs/heads/main` (dispatch de outro ref é ignorado, não derivado).
- Re-simulação com o passo extraído do YAML novo: bootstrap PASS (sugerida 0.40.0 na base pós-bump), tagged PASS (0.40.0), no-releasable honesto (0.39.0, mode nomeado), anomalia → gate rc=1. Instalação pinada executada ponta-a-ponta local (sha256 OK, `cog 7.0.0`).

## Correção pós-ACR r2 (2026-12-13, append-only)

A ACR r2 manteve INCORRECT por 1 HIGH residual: `cog --version` no mesmo passo que anexa ao `$GITHUB_PATH` (que só vale para passos seguintes) → rc=127 em env limpo `[EV]` reproduzido; o teste local anterior estava mascarado por um cog já presente no PATH do dev. Correções:
- Install: verificação por path completo `/tmp/cog-install/x86_64-unknown-linux-musl/cog --version`; reteste em env limpo (`env -i`, sem cog no PATH) rc=0 `[EV]`.
- Gate LOW: o passo final agora exige a presença de `check-result.txt`/`invalid-result.txt`/`suggested-version.txt` antes de julgar — arquivo ausente é `::error::` + rc=1 (testado `[EV]`), nunca verde falso.
- Distinção de erro do cog: o sinal real de no-releasable no cog 7.0.0 é rc=1 + stderr `No conventional commit found to bump…` `[EV]` (range docs-only produz a variante prosa-em-stdout rc=0, também `[EV]`) — o padrão de detecção cobre os dois (`no conventional commit`, case-insensitive, out+err); rc≠0 sem esse sinal vira modo anomalia nomeado com gate vermelho.
- Re-simulados bootstrap/tagged/no-releasable pós-fix: todos com modos e gates corretos `[EV]`. ACR r3 delimitada ao delta (teto de 3 rounds em risco alto: defeito de perda total de funcionalidade no runner).
