# Research - 173

## Causa

`csv_safe` prefixa `'` no export sem uma operação inversa no import. O `'` não é removível de forma inequívoca em geral, mas o par export/import é simétrico se a restauração só remover um `'` inicial seguido de um dos caracteres que o export neutraliza (`= + - @`).

## Alternativas

1. **Não neutralizar no export** - rejeitada: reabre o CSV injection (M1 do #643).
2. **Prefixar com TAB em vez de `'`** - rejeitada: planilhas ainda interpretam; comportamento varia por editor.
3. **Par `neutralize_formula`/`restore_formula` (escolhida)** - mantém a proteção e devolve o valor original no round-trip; um título legítimo `'=x` é indistinguível e vira `=x` (documentado).
4. **Marcador de export no cabeçalho** - rejeitada: muda o formato público e não ajuda CSVs editados à mão.

## Verificação

O contrato de export já afirma `'=SUM(A1)`; o de import passa a incluir uma linha `'=SUM(A1)` e a exigir a tarefa `=SUM(A1)`.
