# Define — 205 responsável no import pela UI

- **Problema:** importar JSON pela tela sem editar o arquivo à mão não atribui responsável — o campo entregue pela spec 204 é inalcançável pela UI.
- **Sucesso verificável:** com um responsável selecionado, itens JSON sem `assignee_id` são importados com esse responsável (visível na lista/board); itens com `assignee_id` explícito (inclusive `null`) não são alterados; sem seleção, o payload vai verbatim (comportamento atual intacto).
- **Não-objetivos:** aplicar o seletor ao CSV (a coluna do arquivo é a fonte; reescrever CSV no cliente arrisca quoting), duplicar guardas de autorização no cliente, mudar o backend.
