# ADR-0007 — Ferramenta de evals e provedor de referência

- Status: Aceita
- Data: 2026-12-20
- Requisitos relacionados: QG-04, EVAL-01 ([plano RF-03](../plans/RF-03.md))

## Contexto

O QG-04 pede evals em todo PR que mude prompt, schema, parser ou adapter. Rodar no CI exige uma chave paga guardada como segredo.

## Decisão

- **Runner próprio em Rust**, um teste marcado `#[ignore]`, que usa o parser e os adapters de produção sobre `evals/<feature>/golden.jsonl`.
- **Sob demanda, na máquina do André**, com a chave dele em variável de ambiente; o relatório vai para `evals/reports/` no mesmo PR.
- **Provedor de referência:** Anthropic, com o modelo padrão do ADR-0011. A nota pela rubrica usa o mesmo provedor.
- **Juiz fixo:** a nota vem sempre de `claude-opus-5-6`, para modelos e prompts diferentes serem comparáveis. Trocar o juiz exige refazer os relatórios comparados.
- **No CI** rodam só os testes de schema e parser com respostas gravadas, sem chave.

## Consequências

- Sem custo nem segredo no CI.
- Depende de disciplina: PR de prompt sem relatório não é aprovado.
- A execução agendada do QG-04 fica para o M7.
