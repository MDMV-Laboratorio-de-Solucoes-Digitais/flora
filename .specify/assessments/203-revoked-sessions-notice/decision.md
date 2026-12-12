# Decision — 203 aviso de sessões encerradas na troca de senha

**Veredito: go** (frontend conforme shape.md; contrato da spec 197 já em produção).

- Fecha o follow-up de UI da spec 197 com a menor superfície possível: o dado já trafega na resposta, falta só exibi-lo onde a troca acontece sem sair da página.
- Critério 80/20 (Anexo F): candidato `REVOKEDUI-221a` IMPLEMENTAÇÃO, 2 × 5 × 1 × 4 × 5 = **200/3125**.
- Risco contido: parse defensivo do campo novo (ausente/ilegível ⇒ 0 ⇒ mensagem atual); nenhum contrato muda.
