# Decision - 165

Veredito: go

- **Herança**: unidade delegada pela sessão de assess MWG do HQ (decisão `go`/`ADAPT`); `inherited_from` registrado no ledger. Herança precede feature nova (0.0/0.1).
- **Classificação**: `IMPLEMENTAÇÃO` de configuração/política + 1 correção de produto (`color-scheme`). Score: impacto 3 × confiança 4 × fechamento 3 × esforço⁻¹ 3 × risco⁻¹ 4 = **432/3125** (anexos em DM ~216; BF-05/BF-06 inelegíveis por autorização).
- **DoD**: `.agents/skills` pinado com lockfile commitado; telemetria off documentada e aplicada onde seguro; `engines`+`browserslist`+alvo escritos; `color-scheme` presente (meta+CSS) com UI escura/clara coerente; scan pinado reexecutado com achados triados no evidence; gates + seed-flow verdes. Fecha os 5 critérios de aceite do INBOX.
- **Limite honesto do pin**: upstream sem semver/tag — o pin reproduzível é o corpus de 215 arquivos versionado no git; o `computedHash` do lockfile serve para detecção de drift (`skills update`), e `experimental_install` não o verifica na CLI 1.7.4 (achado ACR M-1).
