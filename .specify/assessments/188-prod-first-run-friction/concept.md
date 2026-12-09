# Concept: Primeiro uso sem atrito, só frontend

- **Slug**: 188-prod-first-run-friction
- **Created**: 2026-12-09
- **Recommended option**: A — Pacote frontend de primeiro uso

## Options

### Option A — Pacote frontend de primeiro uso (menor viável completa)

- **Sketch**: Sem preferência salva, a primeira pintura segue o tema do sistema operacional (claro ou escuro) e acompanha mudanças do SO enquanto nenhuma escolha manual existir; quem já escolheu Claro/Escuro mantém a escolha. Após o login, existindo exatamente uma organização, o sistema entra nela sozinho chamando o mesmo fluxo de seleção de hoje, mantendo na tela um caminho discreto para trocar ou criar outra organização. No formulário de membros, o erro de envio aparece junto ao formulário/botão (com foco e associação acessível), e o caso "conta já existe" oferece na hora a ação de readmitir reutilizando a conta existente — com texto honesto de que a senha antiga continua a mesma.
- **Appetite**: small (budget, não estimativa) — só `apps/frontend`; nenhum endpoint, migration ou contrato novo.
- **Trade-offs**: ganha os três resultados observáveis sem tocar backend; perde a recuperação de senha perdida (item 4 segue deferido). Tema "`system`" vira terceiro valor persistido ou ausência-de-valor com resolução dinâmica — decisão do specify, com a clarificação aberta de 121 endereçada.
- **Rabbit holes**: flash claro→escuro se o bootstrap não resolver antes da primeira pintura; luta com a guarda de rota `(app)` durante a auto-seleção; auto-seleção falhando (sessão expirada entre login e seleção) não pode virar loop.

### Option B — Pacote A + reset de senha por admin da organização

- **Sketch**: A tudo da opção A, soma-se uma ação de admin que define uma nova senha inicial para a conta local de um membro/ex-membro, revogando sessões e deixando a troca obrigatória no próximo login quando aplicável.
- **Appetite**: medium (budget) — backend Rust + contratos PG + UI + pisos de gate.
- **Trade-offs**: resolve também o caso "senha antiga não anotada" do relato; em troca, abre superfície de auth nova sobre um contrato anti-takeover deliberado (135).
- **Rabbit holes**: quem pode resetar quem (admin→admin/owner?), enumeração de e-mails, serviços de outras organizações da mesma conta, auditoria/notificação, e a interação com `must_change_password` deferida. Cada um desses é uma pergunta de threat model, não de implementação.

### Option C — Só texto (status quo comportamental)

- **Sketch**: Nenhuma mudança de comportamento; apenas reescrever a mensagem de conflito para explicar melhor o caminho de reuso.
- **Appetite**: small.
- **Trade-offs**: custo quase zero; não resolve tema, org única nem a distância do erro — trata só a frase mais visível do sintoma.
- **Rabbit holes**: nenhum; também nenhum ganho mensurável nos três cenários do relato.

## Recommendation

Opção **A**. Ela entrega integralmente os três comportamentos observados em produção dentro de appetite small e só-frontend, preserva as invariantes verificadas (membership validada no endpoint existente, `jti` rotacionado, `409` anti-takeover intacto, preferência manual salva sempre vencendo) e supersede explicitamente dois escopos antigos em vez de fingir que não existiram: o "sem modo `system`" de 121 e o "sem auto-seleção" assumido em 007/008. A opção B é legítima, mas transformar o ciclo em feature de auth mistura dois appetites e dois riscos; fica deferida para ciclo próprio com threat model (item 4 do decide). A opção C não atinge nenhum success metric do problema.

## Out of Scope (for the recommended option)

- Reset de senha por admin, deleção/desativação de contas, "esqueci minha senha" — fora (ciclo próprio ou já excluídos).
- `must_change_password` no primeiro login (Phase 2 de 135) — fora.
- Qualquer mudança em `flora-api`/`flora-core`, migrations SQL e pisos DB — fora.
- Tema como serviço de backend/preferência por usuário no servidor — fora (continua local, como em 121).

## Assumptions to Validate

- `[EV código]` `matchMedia('(prefers-color-scheme: dark)')` + listener cobrem o floor "widely available" do frontend; a validar no specify: ausência de FOUC com o bootstrap pré-pintura (`app.html`) para os dois valores de SO.
- `[EV código]` Chamar a seleção existente com a única org não altera autoridade (backend revalida tudo) — validar no specify: zero-organizações e falha de rede não geram loop nem tela branca.
- `[EV código]` Erro junto ao form com `role="alert"` + foco/`aria-describedby` passa no axe existente — validar com E2E focado em estado de erro (hoje sem cobertura).
- `[NV]` A pessoa real da conta removida consegue utilizar a senha antiga após o reuso; se não consegue, o item 4 (deferido) é o caminho — o specify deve medir/registrar esse desfecho em vez de presumir sucesso.
