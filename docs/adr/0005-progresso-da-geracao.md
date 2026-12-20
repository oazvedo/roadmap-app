# ADR-0005 — Progresso da geração de roadmap

- Status: Proposta
- Data: 2026-12-20
- Requisitos relacionados: RF-03, RNF-06 ([plano RF-03](../plans/RF-03.md))

## Contexto

A geração leva dezenas de segundos e a tela precisa mostrar etapas e percentual. O roadmap vem de uma única chamada ao provedor, que não informa em que etapa está.

## Opções consideradas

1. **Requisição comum, com etapas estimadas no frontend.**
2. **SSE:** o backend emite eventos enquanto espera. Sem ler o streaming do provedor, as etapas também seriam estimadas; lendo, são quatro formatos de streaming a tratar.
3. **Job em segundo plano com consulta periódica:** sobrevive a queda de conexão, mas exige fila, estados e cancelamento próprios.

## Decisão

**Opção 1.** O `POST /roadmaps` responde quando o roadmap está salvo. A tela percorre as cinco etapas do RF-03 pelo tempo decorrido, com o percentual parando em 95 até a resposta chegar, e mostra o tempo decorrido. Cancelar aborta a requisição; a API descarta o trabalho e, com ele, a chamada ao provedor. O RNF-06 prevê esse formato quando não há streaming.

## Consequências

- Muito menos código, e nenhum adapter de streaming antes do RF-09.
- O progresso é uma estimativa, não uma medida.
- Recarregar a página durante a geração perde a geração.
- O proxy do deploy precisa aceitar respostas de até 2 minutos.
