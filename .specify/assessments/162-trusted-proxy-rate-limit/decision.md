# Decision - 162

Veredito: go

- **Critério (0.9/Bloco 5)**: `CORREÇÃO`, consumidor nomeado fora do ciclo, sem autorização pendente, blast radius contido no middleware/config.
- **Score**: impacto 5 × confiança 5 × fechamento 4 × esforço⁻¹ 3 × risco⁻¹ 4 = **1200/3125** (C2 `/metrics` = 900; C3 anexos DM = 384; C5 wildcard = 600 mas bloqueado por operação/[NV]; C4 RLS inelegível sem autorização SE).
- **DoD**: com hops=0 (default) XFF rotacionado não muda o bucket de login; com hops=1 o bucket usa o IP anexado pelo proxy e ignora entries à esquerda. Prova: testes direcionados + gates + CI remota no head do PR.
