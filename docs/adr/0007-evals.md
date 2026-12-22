# ADR-0007 — Ferramenta de evals e provedor de referência

- Status: Aceita
- Data: 2026-12-20 (revisada em 2026-12-22)
- Requisitos relacionados: QG-04, EVAL-01 ([plano RF-03](../plans/RF-03.md))

## Contexto

O QG-04 pede evals em todo PR que mude prompt, schema, parser ou adapter. Rodar no CI exige uma chave paga guardada como segredo.

## Decisão

- **Runner próprio em Rust**, um teste marcado `#[ignore]`, que usa o parser e os adapters de produção sobre `evals/<feature>/golden.jsonl`.
- **Sob demanda, na máquina do André**, com a chave dele em variável de ambiente; o relatório vai para `evals/reports/` no mesmo PR.
- **Provedor de referência:** xAI, porque é a chave que o André tem. O runner também aceita a Anthropic; o padrão dela segue sem medição até haver uma chave.
- **Juiz fixo por provedor:** a nota vem sempre de `grok-4.7` em `high` na xAI e de `claude-opus-5-6` em `high` na Anthropic, para modelos e prompts diferentes serem comparáveis. Trocar o juiz exige refazer os relatórios comparados.
- **No CI** rodam só os testes de schema e parser com respostas gravadas, sem chave.

## Consequências

- Na xAI, o juiz é o mesmo modelo avaliado e pode ser generoso consigo: o André confere alguns roadmaps à mão antes de aprovar o prompt.
- Sem custo nem segredo no CI.
- Depende de disciplina: PR de prompt sem relatório não é aprovado.
- A execução agendada do QG-04 fica para o M7.
