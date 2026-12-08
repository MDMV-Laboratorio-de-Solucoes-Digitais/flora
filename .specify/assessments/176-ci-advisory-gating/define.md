# Define - 176

## Requisitos funcionais

- **FR-001**: um job `changes` MUST calcular `ui` e `deps` a partir do diff, em PR, push e merge_group.
- **FR-002**: `e2e-browser` MUST rodar apenas quando `ui` for verdadeiro; MUST usar cache do Bun e `bun install --frozen-lockfile`.
- **FR-003**: `supply-chain-vet` MUST rodar apenas quando `deps` for verdadeiro.
- **FR-004**: nenhum job required (`frontend-build`, `rust-build`, `db-tests`, `dependency-review`) pode ganhar `needs`/`if` ou mudar de nome.
- **FR-005**: o conjunto `ui` MUST cobrir todo código Rust e frontend, lockfiles, workflows e seeds de e2e; o `deps` MUST cobrir manifestos, lockfile, `deny.toml` e `supply-chain/`.

## Não-objetivos

Path gating dos required, agregador (Fase B2), merge queue (Fase C).

## Critérios de sucesso

- **SC-001**: YAML válido e `check_gate_integrity.py` PASS (4 required, 129).
- **SC-002**: `check_deploy_workflows.py` + self-test PASS.
- **SC-003**: no PR do ciclo, `changes` roda, `e2e` executa (o diff toca o workflow) e `vet` é pulado (sem paths de dependência); o skip de `e2e` fica `[NV]` até um PR docs-only real.
- **SC-004**: `e2e-browser` permanece verde quando executa.
