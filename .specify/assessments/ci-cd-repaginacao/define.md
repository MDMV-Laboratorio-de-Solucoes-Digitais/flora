# Define - CI/CD repaginado (flora)

## Objetivo

Reduzir tempo de espera, runs duplicados e trabalho sem sinal no CI/CD do `flora`, **sem reduzir a confiabilidade** dos gates que hoje sustentam merge autônomo (`frontend-build`, `rust-build`, `db-tests`, `dependency-review`, `strict: true`).

## Requisitos

- **R1 (inviolável)**: nenhum required check, piso, timeout, validação de deploy ou proteção pode ser enfraquecido. Mudanças de proteção/required são Tier 4 (autorização SE).
- **R2**: eliminar runs duplicados do mesmo head (push de feature branch + pull_request; re-runs por `strict`).
- **R3**: path awareness **somente** em nível de job, com um agregador required sempre executado (nunca `paths-ignore` no workflow required).
- **R4**: remover passos que não alteram credibilidade (build duplicado antes de test, e2e rebuildando o que rust-build já compilou, legs DB em 13 processos).
- **R5**: manter o oráculo anti-vacuidade (soma de `passed` por leg contra pisos; `check_gate_integrity.py` dinâmico).
- **R6**: manter deploy staging em push `dev` e produção human-gated em `main`.
- **R7**: toda otimização deve ser mensurável (`duration`, `flake rate`) e reversível.
- **R8**: segurança da cadeia: actions pinadas por SHA, `permissions` mínimas, cache sem segredos e sem `restore-keys` entre fronteiras de confiança.

## Não-objetivos

- Trocar de provedor de CI (Forgejo Actions/GitLab/etc.) sem autorização.
- Adotar monorepo build systems (Nx/Bazel/Pants) para um workspace único.
- Test impact analysis probabilístico em checks required.
- Comprar runners maiores/alternativos sem medição.

## Critérios de sucesso

- **SC-1**: nenhum required check desaparece ou fica vacuamente verde; `check_gate_integrity.py` continua PASS e os pisos somam o total real.
- **SC-2**: tempo de parede do PR (4 required) reduzido de forma mensurável (meta indicativa: ≤ 5 min; baseline atual ~9–10 min).
- **SC-3**: um PR docs-only não executa jobs pesados, mas ainda obtém os 4 required verdes legítimos (agregador).
- **SC-4**: `e2e-browser` deixa de ser o caminho crítico do PR e continua rodando onde importa (UI alterada, merge queue/nightly).
- **SC-5**: `db-tests` mantém 129 contratos executados com pisos, com ganho de 15–40% no tempo de DB.

## Restrições práticas

PB18 obrigatório; Bun no CI e npm no Docker; repo público (runners standard gratuitos); mirror Forgejo read-only; sem segredos no CI além dos webhooks de deploy.
