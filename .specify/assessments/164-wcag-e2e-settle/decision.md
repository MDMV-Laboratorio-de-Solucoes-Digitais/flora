# Decision - 164

Veredito: go

- **Classificação**: `CORREÇÃO` (bug no harness de teste com reprodução em CI e mecanismo provado); falso-vermelho demonstrável, elegível pela exceção de governança da 0.9.
- **Score**: impacto 3 × confiança 5 × fechamento 2 × esforço⁻¹ 4 × risco⁻¹ 5 = **600/3125** (anexos em DM ~216; BF-05/BF-06 inelegíveis por autorização).
- **DoD**: helper estabiliza antes de toda varredura; seed-flow verde localmente na porta alternativa incluindo o audit `/dms (conversation selected)`; e2e-browser remoto SUCCESS nos dois eventos do PR.
