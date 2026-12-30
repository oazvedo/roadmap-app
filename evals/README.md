# Evals

Avaliam as saídas de IA (QG-04, [ADR-0007](../docs/adr/0007-evals.md)). Rodam sob demanda, com a sua chave, e **geram custo na sua conta**.

## EVAL-01: roadmap e EVAL-02: bloqueios

Num terminal seu, na raiz do repositório. O script pede a chave, que não aparece na tela nem fica salva:

```bash
bash evals/rodar.sh grok-4.7 low
```

Sem argumentos, usa `grok-4.7` em `low` e os casos de geração. O terceiro argumento troca o conjunto; para avaliar o pedido de outra versão de uma fase (RF-04):

```bash
bash evals/rodar.sh grok-4.7 low fase
```

 Para a Anthropic, rode o teste `eval_roadmap` direto, com `EVAL_PROVEDOR=anthropic` e `EVAL_CHAVE` no ambiente.

Para os bloqueios (RF-06):

```bash
bash evals/rodar.sh grok-4.7 low bloqueios
```

O EVAL-02 não usa juiz: cada caso de `bloqueios/golden.jsonl` diz o que tem de ser apontado (`expected`), o que pode (`allowed`) e o que não pode aparecer. Passa só sem nenhum caso reprovado.

- `reports/`: o relatório de cada execução, que vai no PR.
- `planos/`: os roadmaps gerados, para conferir à mão. Fora do git.
- `roadmap/golden.jsonl`: os casos. `weeksToTarget` vira o prazo, contado a partir de hoje.
- `fase/golden.jsonl`: os casos de outra versão de uma fase. `position` diz qual fase é trocada.
- `fase/juiz.v1.md`: a mesma rubrica, lida para uma fase só; usa o formato de `roadmap/juiz.v1.json`.
- `roadmap/juiz.v1.md` e `juiz.v1.json`: rubrica e formato da nota.
