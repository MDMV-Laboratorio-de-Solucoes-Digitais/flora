# Decision: remover caminhos mortos de delete/restore/purge de arquivos

- **Slug**: 222-purge-consistency
- **Decided**: 2026-12-13
- **Verdict**: go
- **Artifacts reviewed**: intake.md ✓ · research.md ✓ · problem.md ✓ · concept.md ✓ (`.specify/assessments/222-purge-consistency/concept.md@2026-12-13`)
- **Scale**: rota curta — 1 eixo sequencial (`censo-delete-purge`) · 5 itens · completa com shape mínimo

## Scorecard

| Criterion | Rating | Justification |
|---|---|---|
| Problem validity | adequate | Inconsistências reais provadas por leitura (órfãos/ordem invertida/restore sem blob), mas em código sem chamador — teto adequate. |
| Evidence strength | strong | Censo de chamadores completo (zero) + leitura integral dos caminhos `[EV-local]`. |
| Value vs. cost of inaction | adequate | Fecha o resíduo "purge↔DB" do checklist com custo mínimo; adiar mantém armadilhas datadas. |
| Feasibility / appetite fit | strong | Remoção mecânica em 3 arquivos, 1 impl, sem migration/piso; compilador prova. |
| Strategic fit | strong | Mesma doutrina das specs 220/221; deixa o desenho do janitor futuro explícito e correto. |
| Risk posture | adequate | Risco residual = chamador oculto (mitigado pelo compilador) e leg de arquivos (executada). |

Lock check: ① problem adequate ✓ · ② evidence strong ✓ · ③ `Recommended option: Option 2 ≠ none` ✓.

## Disposition matrix

| Item | Disposition | V | P | D | I | Justificativa (1 linha) |
|---|---|---|---|---|---|---|
| 1. Remover `purge_old_files`/`purge_old` (órfãos de blob) | ADOPT | A | A | A | A | Apaga linhas sem tocar bytes; zero chamadores. |
| 2. Remover `delete_file` do service (blob antes do UPDATE) | ADOPT | A | A | A | A | Ordem invertida vs padrão da spec 134; DELETE vivo já usa a forma certa. |
| 3. Remover `restore_file`/`restore` de arquivos | ADOPT | A | A | M | A | Restaura metadado de blob já removido; sem rota nem chamador. |
| 4. Implementar purge FORCE-safe completo agora | AVOID | A | M | B | B | Machinery sem consumidor (sem scheduler/rota) — filtro de consumidor. |
| 5. Janitor de retenção agendado | DEFER | M | M | M | A | Só com consumidor nomeado; desenho correto registrado no concept. |

Counts: DEFER 1 · AVOID 1 · REJECT 0 (5 itens).
Divergência: nenhuma no selecionado (Option 2 = itens 1–3 ADOPT).

## Verdict & Rationale

**go** — specify Option 2. O caminho vivo de DELETE já é consistente (spec 134); o resíduo purge↔DB vive só nos três caminhos mortos, cujas remoções eliminam órfãos, ordem invertida e restore quebrado de uma vez, sem tocar comportamento observável.

## If go — Handoff to `/speckit.specify`

- **Problem**: três operações públicas de arquivo inconsistentes DB↔storage e sem chamadores (purge órfão, delete com blob antes do UPDATE, restore sem blob).
- **Chosen approach**: remover service+trait+impl dos três; manter o DELETE vivo; provar com compilador + leg de arquivos.
- **In scope**: `file_service.rs`, `file_repository.rs`, trait `FileRepository`, leg de arquivos como prova.
- **Out of scope**: janitor/agendador; rota de restore; purge de tasks; schema/migrations; DELETE vivo.
- **Success metrics**: grep dos nomes em arquivos = 0 em *.rs; workspace verde; leg arquivos verde; oráculo 170.
- **Carried-forward unknowns**: A1 (leg) e A2 (chamador oculto) provados por execução; NC-1/NC-2 respondidas no research.

## Auditoria lexical (§7)

- `Verdict: go` presente e uniforme ✓ · contagem DEFER/AVOID/REJECT = 1/1/0 ✓
- Trava: problem adequate ✓ · evidence strong ✓ · `Recommended option ≠ none` ✓
- Nenhum `strong` só com `[NV]`/`[INF]` ✓ · `Concept:` declarado ✓ · `Artifacts reviewed:` completo ✓
- Specify só com R1 ao lado (gatilho do operador + este `Verdict: go`) ✓
