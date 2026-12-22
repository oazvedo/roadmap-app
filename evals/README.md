# Evals

Avaliam as saídas de IA (QG-04, [ADR-0007](../docs/adr/0007-evals.md)). Rodam sob demanda, com a sua chave, e **geram custo na sua conta**.

## EVAL-01: roadmap

Em `backend/`, num terminal seu. Cole a linha inteira, depois a chave (ela não aparece) e Enter:

```bash
read -rsp "Chave: " EVAL_CHAVE && EVAL_CHAVE="$EVAL_CHAVE" EVAL_MODELO=grok-4.7 EVAL_ESFORCO=low cargo test -p infra --test eval_roadmap -- --ignored --nocapture; unset EVAL_CHAVE
```

`EVAL_PROVEDOR` aceita `xai` (padrão) e `anthropic`. Sem modelo e esforço, vale o padrão do ADR-0011.

- `reports/`: o relatório de cada execução, que vai no PR.
- `planos/`: os roadmaps gerados, para conferir à mão. Fora do git.
- `roadmap/golden.jsonl`: os casos. `weeksToTarget` vira o prazo, contado a partir de hoje.
- `roadmap/juiz.v1.md` e `juiz.v1.json`: rubrica e formato da nota.
