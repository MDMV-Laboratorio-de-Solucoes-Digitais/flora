# Define — 211 IdP claim hardening

## Problema
Quatro resíduos determinísticos da entrega 209: cobertura incompleta do fallback (sessão não asseverada no caso ausente; branch não-mapeado sem contrato), misconfig silenciosa possível (nome reservado como claim), e estado stale de workspace entre sessões no cliente.

## Conceito
Fechar os quatro pontos sem mudar comportamento observável bem-sucedido: (1) contrato do caso ausente ganha assert da row da sessão (nil); (2) fase não-mapeada no mesmo contrato (claim presente, org inexistente ⇒ mesmo fallback nil); (3) `OidcConfig::validate` rejeita nomes de campos tipados do ID token (fail-fast no startup em vez de feature silenciosamente morta); (4) `login()` limpa `workspaceId` como `setOrganization` já faz — autenticação fresca nunca herda workspace de sessão anterior.
