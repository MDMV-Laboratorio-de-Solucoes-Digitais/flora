# Concept - 159

Presença best-effort no processo: `PresenceTracker` conta sockets por usuário; primeira conexão publica Online, última saída Offline. Evento `PresenceChanged` no alvo Organization, entregue a todos os sockets da organização (sem assinatura), com filtro de organização. Frontend mantém listener e mostra Online/Offline no header da conversa selecionada. REST continua autoritativo; presença é efêmera.

Alternativas: assinatura por conversa (fanout maior), polling (custo), persistência (schema).