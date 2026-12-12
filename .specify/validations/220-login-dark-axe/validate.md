# Validate — 220 axe do login público e do dark mode (spec 202) (R4)

**Veredito: aprovado** (as cinco auditorias passam com zero achados, sem tocar produto).

- [x] FR-001: `/login` auditado em contexto sem sessão (prova de renderização pelo placeholder) — zero violações.
- [x] FR-002: forçada e seção Senha auditadas em dark mode via o mesmo `enableDarkMode` do seed-flow — zero violações.
- [x] FR-003: helper único inalterado; arranjos de storage dos casos light preservados.
- [x] FR-004: diff só no spec e2e (+ artefatos); nenhuma supressão de asserção; unitárias reexecutadas verdes.
- [ ] CI remoto GREEN no head exato + ACR independente — pendentes até o PR.
- [NV] Variantes com `?error=` no login (mesma página auditada; ramo de mensagem coberto pela suíte client do ciclo 213); Safari/iOS.
