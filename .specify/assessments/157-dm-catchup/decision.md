# Decision - 157

**Veredito: go**

`IMPLEMENTACAO`: `impacto 4 × confiança 4 × fechamento 4 × esforço⁻¹ 3 × risco⁻¹ 4 = 768/3125`. Consumidor: participante que reconecta e recebe mensagens perdidas sem reload. DoD: `after` retorna só posteriores; no `open` a página busca após o último id e faz merge; contrato existente cobre; sem migration. Fora: multi-instância, catch-up cross-device.