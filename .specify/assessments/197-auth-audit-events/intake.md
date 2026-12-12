# Intake — 197 eventos de auditoria de autenticação

- **Origem:** advisory da ACR do PR #801 ("a contagem de revogadas é retornada pelo repo e descartada no handler — sem log/auditoria do evento") + ROADMAP P1 de observabilidade ("observabilidade real ausente"; OTLP não exporta — eventos estruturados no tracing são a matéria-prima).
- **Estado:** login por senha e troca de senha não emitem nenhum evento estruturado; a contagem de sessões revogadas na troca (spec 193) é descartada (`_revoked_count`) e invisível fora do banco.
