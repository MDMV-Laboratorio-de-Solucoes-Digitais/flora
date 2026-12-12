# Spec 211 — IdP claim hardening

## Objetivo
Fechar os quatro advisories determinísticos da ACR do ciclo 227 sobre a fiação IdP→tenant, sem mudar nenhum comportamento bem-sucedido.

## Requisitos
- FR-001: `OidcConfig::validate` rejeita `idp_org_claim` (após trim) igual a qualquer campo tipado do ID token — `sub`, `iss`, `aud`, `exp`, `nonce`, `email`, `email_verified`, `name` — com erro `Configuration`. Match exato (nomes são case-sensitive em JSON).
- FR-002: O contrato do callback com claim configurada-e-ausente assevera também a row da sessão persistida com `organization_id` nil (paridade com os contratos irmãos).
- FR-003: No mesmo contrato, segunda fase: claim presente com org **não mapeada** no DB ⇒ fallback nil idêntico (resposta sem `organization_id`, `next_step=select_or_create_organization`, claims nil, sessão nil).
- FR-004: `AuthState.login()` limpa `workspaceId` (autenticação fresca nunca herda o workspace da sessão anterior), espelhando `setOrganization`/`logout`.
- FR-005: Nenhuma mudança de comportamento nos caminhos bem-sucedidos (feature off, resolução com sucesso, login por senha, `setOrganization`) — contratos/units pré-existentes verdes sem afrouxamento.

## Não-objetivos
Timing-oracle do resolver; races catch-up×load-older (226); qualquer mudança de piso/gate.
