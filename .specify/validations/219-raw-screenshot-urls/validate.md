# Validate — 219 URLs raw obrigatórias nos embeds de screenshot (spec 201) (R4)

**Veredito: aprovado.**

- [x] FR-001: bullet emendado no `AGENTS.md` prescrevendo URLs raw absolutas e proibindo o formato blob (com a razão).
- [x] FR-002: embeds vivos corrigidos e verificados por releitura (`gh` body/comments) + `curl` 200 image/png; nenhum código de produto no diff.
- [ ] CI remoto GREEN no head exato + ACR independente — pendentes até o PR.
- [NV] Renderização final na UI web do GitHub (paths e content-type provados; a conferência visual é do operador/SWE).
