# Source eixo: adversarial-seguranca

- **Pergunta**: (a) que invariante de autoridade tenant uma auto-seleção de org teria de preservar? (b) fatos de segurança da senha inicial criada por admin? (c) a tentativa falha (409) aplicou a senha gerada visível na screenshot?
- **Responsável**: subagente explore `ses_da496c45cffeHKF0Qiey2r5Mld`; verificação do orquestrador em `rbac.rs:694-712`, `PasswordGeneratorField.svelte:47-54`.
- **Gatilhos adversariais** (§2 do prompt do ciclo): credencial no tema (screenshot) + área de auth/sessão ⇒ eixo justificado.
- **Selos**: `[EV]` lido no código em 2026-12-09; `[INF]` inferência marcada; `[NV]` não verificado.

## Achados (verificados)

- (a) `[EV]` Autoridade por request = sessão DB por `jti` casando com claims JWT (`user_id`/`organization_id`, inclusive nil pré-seleção) — `extractors/auth.rs:37-90,246-252`; org nunca vem de header/body. `POST /select-organization` valida membership em `TenantTx`, rotaciona `jti`, revoga a sessão anterior só pós-commit (`auth.rs:324-405`).
- (a) `[INF]` Invariante para auto-seleção: org derivada das memberships verificadas do usuário autenticado, validada no backend e vinculada via sessão server-side. Auto-seleção **frontend** chamando o mesmo endpoint a preserva integralmente; confiar em estado/header do cliente a quebraria.
- (b) `[EV]` Política de senha: 15–1024 chars + maiúscula/minúscula/dígito/símbolo (`password_service.rs:17-20,94-101`; `validation.rs:69-117`), Argon2id com salt `OsRng` por hash. DTO de resposta não contém senha/hash (`rbac.rs:621-628`); `Debug` de `AddMemberRequest` redige a senha (`rbac.rs:91-100`); criar membro **não** emite sessão para o novo usuário.
- (b) `[EV]` UI: gerar senha **revela** o campo (`PasswordGeneratorField.svelte:47-54` — verificado) e copiar usa `navigator.clipboard` com fallback revelar+selecionar (`:66-89`); sem timer de auto-ocultação. Esse reveal-on-generate é desenho deliberado de 135/137 (admin precisa ver/copiar para entregar), não vazamento acidental do backend.
- (c) `[EV]` A tentativa duplicada **não** aplicou a senha da screenshot: hash é calculado em memória antes da tx (`rbac.rs:695-699`), o `find_by_email_in_tx` retorna 409 **antes** de `create_in_tx` (`:605-615` — verificado) e nenhum update toca a linha existente (`set_password_hash_if_absent` sem chamador em `flora-api`). A visibilidade explica-se pelo reveal-on-generate + valor retido no estado local após a falha (`MemberManager.svelte:174-184`).
- `[INF]` Risco residual da screenshot: se aquela senha gerada foi reutilizada em qualquer outro lugar pelo operador, deve ser tratada como exposta; quanto à conta Flora do relato, ela não se tornou a credencial da conta existente. Estado em produção: `[NV]`.

## Destino da NC

- NC-2: reforça fonte (invariante server-side preservada). NC-3: o `409` anti-takeover é contrato de segurança (135) — qualquer reset futuro não pode derrubá-lo por inferência a partir de e-mail conhecido.

## Lacunas

- `[NV]` Estado em prod (DB/audit), clipboard/histórico e shoulder-surfing não examinados; entropia do gerador é afirmação de comentário, não medida independente.
