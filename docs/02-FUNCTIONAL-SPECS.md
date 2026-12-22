# 02 — Especificações Funcionais

> Formato: cada requisito tem descrição, regras, critérios de aceite (`CA-xx.y`) e cenários BDD em Gherkin (pt-BR).
> Convenção Gherkin: `Funcionalidade`, `Contexto`, `Cenário`, `Esquema do Cenário`, `Dado`, `Quando`, `Então`, `E`, `Mas`, `Exemplos`.

## Resumo dos requisitos

| ID | Requisito | Prioridade | Status |
|---|---|---|---|
| RF-01 | Cadastro e autenticação | Must | Proposto |
| RF-02 | Configuração BYOK e teste de chave | Must | Proposto |
| RF-03 | Geração de roadmap por IA | Must | Proposto |
| RF-04 | Revisão, edição e aceite de fases | Must | Proposto |
| RF-05 | Notas diárias vinculadas a tarefas | Must | Proposto |
| RF-06 | Detecção de bloqueios por IA | Must | Proposto |
| RF-07 | Checklist de skills por fase | Must | Proposto |
| RF-08 | Validação de skill por evidência (link) | Should | Proposto |
| RF-09 | Entrevista simulada com feedback | Should | Proposto |
| RF-10 | Resumo de portfólio por fase | Should | Proposto |
| RF-11 | Exportação e exclusão de dados da conta | Must | Proposto |
| RF-12 | Painel e primeiros passos | Should | Proposto |
| RF-14 | Login com Google e GitHub | Must | Proposto |
| RF-15 | Recuperação de senha e confirmação de e-mail | Must | Proposto |
| RF-16 | Tour guiado | Should | Proposto |
| RF-17 | Notificações e toasts | Should | Proposto |

> O RF-13 está reservado para o menu lateral, ainda em rascunho.

---

## RF-01 — Cadastro e autenticação

**Descrição:** O usuário cria uma conta com e-mail e senha e acessa apenas os próprios dados. O login com Google e GitHub está no [RF-14](#rf-14--login-com-google-e-github), e a recuperação de senha, no [RF-15](#rf-15--recuperação-de-senha-e-confirmação-de-e-mail). Decisões técnicas em [ADR-0006](./adr/0006-autenticacao-e-sessao.md); telas em [11 §6](./11-VISUAL-IDENTITY.md#6-layout-das-telas-públicas-login-e-cadastro).

**Regras**
- E-mail único, armazenado sem espaços nas pontas e em minúsculas.
- Senha com no mínimo 10 e no máximo 128 caracteres, armazenada com hash Argon2id.
- Após 5 tentativas falhas para o mesmo e-mail em 15 minutos, bloquear novas tentativas desse e-mail por 15 minutos, mesmo com a senha certa.
- Login com e-mail inexistente ou senha errada mostra a mesma mensagem ("E-mail ou senha incorretos."), para não revelar quais e-mails têm conta.
- O cadastro exige aceite da Política de Privacidade (RNF-11); a data do aceite é guardada.
- Cadastro bem-sucedido já deixa o usuário logado.
- Sair encerra a sessão no servidor, não só no navegador.

**Critérios de aceite**
- CA-01.1: Não é possível cadastrar dois usuários com o mesmo e-mail.
- CA-01.2: Senhas nunca são armazenadas ou logadas em texto puro.
- CA-01.3: Toda rota autenticada retorna 401 sem sessão válida.
- CA-01.4: A 6ª tentativa de login em 15 minutos para o mesmo e-mail é recusada com a mensagem de bloqueio, mesmo com a senha certa.
- CA-01.5: E-mail inexistente e senha errada retornam a mesma resposta.
- CA-01.6: Depois de sair, o cookie da sessão antiga não autentica mais nenhuma requisição.
- CA-01.7: Cadastro sem aceite da Política de Privacidade é recusado e nenhuma conta é criada.

~~~gherkin
# language: pt
Funcionalidade: RF-01 Cadastro e autenticação

  Cenário: Cadastro com sucesso
    Dado que não existe usuário com o e-mail "ana@example.com"
    Quando eu me cadastro com "ana@example.com" e uma senha válida
    Então minha conta é criada
    E sou direcionada para o painel, com o tour aberto (RF-16)

  Cenário: E-mail já cadastrado
    Dado que já existe usuário com o e-mail "ana@example.com"
    Quando tento me cadastrar com "ana@example.com"
    Então vejo a mensagem "Este e-mail já está em uso"
    E nenhuma nova conta é criada

  Cenário: Login com senha errada
    Dado que existe usuário com o e-mail "ana@example.com"
    Quando entro com "ana@example.com" e uma senha errada
    Então vejo a mensagem "E-mail ou senha incorretos."
    E continuo deslogada

  Cenário: Bloqueio após 5 falhas
    Dado que errei a senha de "ana@example.com" 5 vezes nos últimos 15 minutos
    Quando entro com "ana@example.com" e a senha certa
    Então vejo a mensagem "Muitas tentativas sem sucesso. Por segurança, o login está bloqueado por 15 minutos."
    E continuo deslogada

  Cenário: Sair
    Dado que estou autenticada como "ana@example.com"
    Quando clico em "Sair"
    Então volto para a tela de login
    E a sessão anterior não dá mais acesso à área logada
~~~

---

## RF-02 — Configuração BYOK e teste de chave

**Descrição:** O usuário escolhe um provedor de LLM, informa a chave de API (e modelo, quando aplicável) e testa a chave antes de salvar. A chave é criptografada em repouso (RNF-01).

**Provedores suportados no MVP**
| Provedor | Identificador | Observação |
|---|---|---|
| Anthropic (Claude) | `anthropic` | API nativa |
| OpenAI (GPT) | `openai` | API nativa |
| xAI (Grok) | `xai` | Compatível com API OpenAI |
| Compatível com OpenAI | `openai_compatible` | URL base informada pelo usuário (ex.: gateways, modelos locais expostos) |

**Regras**
- O teste de chave faz uma chamada mínima ao provedor (ex.: listar modelos ou gerar 1 token).
- A chave só é salva se o teste passar, ou se o usuário confirmar salvar mesmo com falha temporária (rate limit/timeout). Chave inválida nunca é salva.
- Depois de salva, a chave é exibida apenas mascarada: prefixo curto + `••••` + últimos 4 caracteres (ex.: `sk-ant-••••7f3a`).
- O usuário pode trocar (rotacionar) ou remover a chave a qualquer momento.
- Sem chave válida, as funções de IA ficam bloqueadas com CTA para configurar.

**Critérios de aceite**
- CA-02.1: Chave válida → teste retorna sucesso e a chave é salva criptografada.
- CA-02.2: Chave inválida/não autorizada → mensagem "Chave inválida ou sem permissão" e nada é salvo.
- CA-02.3: Rate limit ou cota excedida → mensagem específica, distinta de chave inválida.
- CA-02.4: Após salvar, nenhuma resposta da API contém a chave em texto puro.
- CA-02.5: Rotação substitui a chave antiga; a antiga não pode mais ser usada pelo sistema.
- CA-02.6: Remoção apaga o material criptografado e desativa as funções de IA.
- CA-02.7: A chave nunca aparece em logs, mensagens de erro ou telemetria.

~~~gherkin
# language: pt
Funcionalidade: RF-02 Configuração BYOK e teste de chave

  Contexto:
    Dado que estou autenticada como "ana@example.com"

  Cenário: Salvar chave válida
    Dado que escolho o provedor "Anthropic"
    E informo uma chave de API válida
    Quando clico em "Testar e salvar"
    Então o sistema testa a chave no provedor
    E vejo "Chave validada e salva"
    E a chave aparece mascarada como "sk-ant-••••" seguido dos 4 últimos caracteres

  Esquema do Cenário: Falhas no teste de chave
    Dado que escolho o provedor "<provedor>"
    E o provedor responde com "<erro_provedor>"
    Quando clico em "Testar e salvar"
    Então vejo a mensagem "<mensagem>"
    E a chave <persistencia>

    Exemplos:
      | provedor  | erro_provedor      | mensagem                                   | persistencia |
      | OpenAI    | 401 unauthorized   | Chave inválida ou sem permissão            | não é salva  |
      | xAI       | 429 rate limit     | Limite de requisições atingido. Tente novamente em instantes | pode ser salva após confirmação |
      | Anthropic | 402/429 quota      | Cota ou créditos esgotados no provedor     | pode ser salva após confirmação |
      | OpenAI    | timeout            | O provedor não respondeu a tempo           | pode ser salva após confirmação |

  Cenário: Chave nunca retorna em texto puro
    Dado que tenho uma chave salva
    Quando consulto minhas configurações de IA
    Então a resposta contém apenas a chave mascarada
    E não contém a chave completa

  Cenário: Rotacionar chave
    Dado que tenho uma chave salva terminada em "7f3a"
    Quando salvo uma nova chave válida terminada em "b21c"
    Então a chave exibida passa a terminar em "b21c"
    E a chave anterior é descartada

  Cenário: Remover chave
    Dado que tenho uma chave salva
    Quando removo a chave
    Então as funções de IA ficam indisponíveis
    E vejo o convite para configurar uma nova chave

  Cenário: Usar função de IA sem chave configurada
    Dado que não tenho chave de IA configurada
    Quando tento gerar um roadmap
    Então vejo "Configure sua chave de IA para continuar"
    E nenhuma chamada a provedor de LLM é feita
~~~

---

## RF-03 — Geração de roadmap por IA

**Descrição:** A partir do cargo-alvo e do contexto do usuário, a IA gera um roadmap com fases ordenadas, cada uma com objetivo, duração estimada, tópicos de estudo, tarefas e skills (técnicas e comportamentais).

**Entradas**
| Campo | Obrigatório | Regra |
|---|---|---|
| Cargo-alvo | Sim | 3 a 120 caracteres (ex.: "Tech Lead") |
| Cargo/nível atual | Sim | Texto livre curto |
| Anos de experiência | Não | 0 a 50 |
| Stack/área atual | Não | Lista de até 20 itens, de até 120 caracteres cada |
| Horas disponíveis por semana | Não | 1 a 60 |
| Prazo desejado | Não | Data futura |
| Objetivos/observações | Não | Até 2.000 caracteres |

**Fluxo de entrada (conversa)**
- A interface é uma conversa em etapas, não um formulário: a IA pergunta primeiro o **cargo atual**, depois o **cargo-alvo**.
- Em seguida oferece a etapa opcional "Quer detalhar?" com os demais campos (anos de experiência, stack, horas por semana, prazo, objetivos e observações). A pessoa pode pular e ir direto à geração.
- As mesmas validações da tabela acima valem em cada resposta; uma resposta inválida mostra o erro e repete a pergunta, sem chamar o provedor de IA.
- Durante a geração, o progresso mostra etapas nomeadas e um percentual: pesquisando o que o cargo-alvo exige, mapeando tópicos de estudo, levantando skills técnicas, levantando soft skills e organizando em etapas.

**Regras**
- O roadmap é criado com status `draft`; as fases nascem com status `proposed`.
- Saída do LLM em JSON validado contra schema (RNF-13). Se inválida, 1 retry automático com instrução de correção; se falhar de novo, erro amigável.
- Entre 3 e 8 fases; cada fase com 3 a 12 tópicos, 3 a 15 tarefas e 3 a 12 skills, com pelo menos 1 skill comportamental (`soft`).
- Progresso exibido durante a geração (streaming/etapas), com limite de tempo (RNF-06).
- O usuário pode ter vários roadmaps, mas apenas um `active` por vez.

**Critérios de aceite**
- CA-03.1: Com entradas válidas e chave válida, um roadmap `draft` é criado com fases, tarefas e skills.
- CA-03.2: Cargo-alvo vazio → erro de validação, sem chamada ao LLM.
- CA-03.3: Durante a geração, a UI mostra estado de progresso.
- CA-03.4: Saída inválida após retry → mensagem de erro e nenhum roadmap parcial salvo.
- CA-03.5: Timeout → usuário pode tentar de novo sem perder as entradas preenchidas.
- CA-03.6: A conversa pergunta o cargo atual e depois o cargo-alvo, nessa ordem.
- CA-03.7: A etapa de detalhes é opcional: pular leva direto à geração.
- CA-03.8: Cada fase gerada traz tópicos, tarefas e skills, com pelo menos uma skill comportamental.

~~~gherkin
# language: pt
Funcionalidade: RF-03 Geração de roadmap por IA

  Contexto:
    Dado que estou autenticada
    E tenho uma chave de IA válida configurada

  Cenário: Gerar roadmap para Tech Lead
    Dado que informo o cargo-alvo "Tech Lead"
    E informo o cargo atual "Desenvolvedor Pleno"
    Quando solicito a geração do roadmap
    Então vejo o progresso da geração
    E recebo um roadmap em rascunho com entre 3 e 8 fases
    E cada fase contém objetivo, tarefas e skills
    E todas as fases estão com status "proposta"

  Cenário: Conversa em etapas
    Quando abro a geração de roadmap
    Então a IA pergunta "qual é o seu cargo atual?"
    E depois de eu responder, pergunta qual cargo quero alcançar
    E depois de eu responder, oferece detalhar com campos opcionais
    E posso pular os detalhes e iniciar a geração

  Cenário: Cargo-alvo obrigatório
    Dado que deixo o cargo-alvo em branco
    Quando solicito a geração do roadmap
    Então vejo "Informe o cargo-alvo"
    E nenhuma chamada ao provedor de IA é feita

  Cenário: Resposta da IA fora do formato esperado
    Dado que o provedor de IA retorna uma resposta inválida duas vezes seguidas
    Quando solicito a geração do roadmap
    Então vejo "Não foi possível gerar o roadmap. Tente novamente."
    E nenhum roadmap é salvo

  Cenário: Tempo limite na geração
    Dado que o provedor de IA não responde dentro do tempo limite
    Quando solicito a geração do roadmap
    Então vejo a opção "Tentar novamente"
    E os dados que preenchi continuam no formulário
~~~

---

## RF-04 — Revisão, edição e aceite de fases

**Descrição:** O usuário revisa cada fase proposta, pode editar (título, objetivo, tópicos, tarefas, skills, ordem) e aceita fase a fase. O roadmap fica `active` quando pelo menos a primeira fase é aceita.

**Regras**
- Status da fase: `proposed` → `accepted` → `in_progress` → `completed`; também `rejected`.
- Fases devem ser aceitas em ordem; a fase N+1 só pode ser iniciada quando a fase N estiver aceita.
- É possível pedir à IA para **regenerar uma fase** com instruções do usuário (ex.: "mais foco em gestão de pessoas").
- Editar uma fase aceita mantém o status `accepted`, mas registra `updated_at`.
- Concluir fase exige todas as tarefas obrigatórias concluídas (ou marcadas como dispensadas pelo usuário).
- O roadmap é exibido como trilha vertical de fases numeradas, com o estado de cada uma (concluída, em andamento, proposta). Cada fase mostra seus tópicos, skills e soft skills separados.

**Critérios de aceite**
- CA-04.1: Aceitar fase muda seu status para `accepted`.
- CA-04.2: Aceitar a primeira fase ativa o roadmap.
- CA-04.3: Edições do usuário são persistidas e não são sobrescritas pela IA sem ação explícita.
- CA-04.4: Regenerar fase substitui apenas aquela fase e mantém as demais.
- CA-04.5: Não é possível aceitar a fase N+1 se a fase N não estiver aceita.
- CA-04.6: A fase exibe tópicos, skills técnicas e soft skills em grupos separados.

~~~gherkin
# language: pt
Funcionalidade: RF-04 Revisão, edição e aceite de fases

  Contexto:
    Dado que tenho um roadmap em rascunho para "Tech Lead" com 5 fases propostas

  Cenário: Editar fase antes de aceitar
    Quando altero o título da fase 1 para "Fundamentos de liderança técnica"
    E removo a tarefa "Curso de Kubernetes"
    E aceito a fase 1
    Então a fase 1 fica com status "aceita"
    E as alterações feitas são mantidas
    E o roadmap fica com status "ativo"

  Cenário: Aceitar fases fora de ordem
    Dado que a fase 1 ainda está "proposta"
    Quando tento aceitar a fase 2
    Então vejo "Aceite a fase anterior primeiro"
    E a fase 2 continua "proposta"

  Cenário: Regenerar uma fase com instruções
    Dado que a fase 3 está "proposta"
    Quando peço para regenerar a fase 3 com a instrução "mais foco em gestão de pessoas"
    Então apenas a fase 3 é substituída por uma nova proposta
    E as demais fases permanecem inalteradas

  Cenário: Rejeitar uma fase
    Quando rejeito a fase 4
    Então a fase 4 fica com status "rejeitada"
    E posso regenerá-la ou criar uma fase manualmente
~~~

---

## RF-05 — Notas diárias vinculadas a tarefas

**Descrição:** O usuário registra notas de progresso (o que fez, dúvidas, dificuldades) e pode vinculá-las a uma ou mais tarefas do roadmap, ou marcá-las como concluídas.

**Regras**
- Nota com 1 a 5.000 caracteres; data da nota padrão = hoje, editável.
- Uma nota pode estar vinculada a 0..N tarefas do próprio usuário.
- Marcar tarefa como concluída atualiza o progresso da fase.
- Notas podem ser editadas e excluídas pelo autor.

**Critérios de aceite**
- CA-05.1: Nota salva aparece no diário ordenada por data decrescente.
- CA-05.2: Nota vinculada a tarefa aparece também no detalhe da tarefa.
- CA-05.3: Não é possível vincular nota a tarefa de outro usuário.
- CA-05.4: Progresso da fase = tarefas concluídas / tarefas não dispensadas.

~~~gherkin
# language: pt
Funcionalidade: RF-05 Notas diárias vinculadas a tarefas

  Contexto:
    Dado que tenho um roadmap ativo com a fase 1 "aceita"
    E a fase 1 tem a tarefa "Conduzir 1:1 com o time"

  Cenário: Registrar nota vinculada a uma tarefa
    Quando crio a nota "Fiz a primeira 1:1, mas travei ao dar feedback difícil"
    E vinculo a nota à tarefa "Conduzir 1:1 com o time"
    Então a nota aparece no meu diário
    E a nota aparece no detalhe da tarefa "Conduzir 1:1 com o time"

  Cenário: Concluir tarefa
    Quando marco a tarefa "Conduzir 1:1 com o time" como concluída
    Então o progresso da fase 1 é recalculado

  Cenário: Nota vazia
    Quando tento salvar uma nota sem conteúdo
    Então vejo "Escreva algo na nota"
    E nenhuma nota é salva

  Cenário: Vincular nota a tarefa de outro usuário
    Dado que existe uma tarefa pertencente a outro usuário
    Quando tento vincular minha nota a essa tarefa
    Então recebo erro de acesso negado
    E o vínculo não é criado
~~~

---

## RF-06 — Detecção de bloqueios por IA

**Descrição:** A IA cruza as notas diárias com as tarefas e skills do roadmap para identificar onde o usuário está travado e sugerir próximos passos.

**Regras**
- Análise disparada manualmente ("Analisar progresso") ou automaticamente 1x por dia se houver notas novas (configurável).
- Usa notas dos últimos 14 dias (configurável) + tarefas/skills da fase atual.
- Sinais de bloqueio: menções repetidas de dificuldade na mesma tarefa/skill; tarefa `in_progress` sem avanço há ≥ 7 dias; notas com dúvidas não resolvidas.
- Saída estruturada: lista de bloqueios com `task_id`/`skill_id`, severidade (`low`|`medium`|`high`), evidências (trechos/IDs de notas) e sugestões.
- Sem notas suficientes (< 3 notas no período) → informar que faltam dados, sem chamar o LLM.
- Bloqueio resolvido quando a tarefa é concluída ou o usuário marca "resolvido".

**Critérios de aceite**
- CA-06.1: Análise retorna bloqueios referenciando apenas tarefas/skills/notas do próprio usuário.
- CA-06.2: Cada bloqueio mostra evidências rastreáveis às notas.
- CA-06.3: Poucas notas → mensagem informativa, sem custo de LLM.
- CA-06.4: Saída inválida do LLM é tratada conforme RNF-13/RNF-14.

~~~gherkin
# language: pt
Funcionalidade: RF-06 Detecção de bloqueios por IA

  Contexto:
    Dado que tenho um roadmap ativo
    E tenho uma chave de IA válida configurada

  Cenário: Detectar bloqueio recorrente
    Dado que registrei nos últimos 7 dias 3 notas citando dificuldade em "Dar feedback difícil"
    Quando solicito "Analisar progresso"
    Então vejo um bloqueio relacionado à tarefa "Dar feedback difícil"
    E o bloqueio mostra as notas usadas como evidência
    E o bloqueio traz sugestões de próximos passos

  Cenário: Tarefa parada há muito tempo
    Dado que a tarefa "Desenhar proposta de arquitetura" está em andamento há 10 dias sem notas de avanço
    Quando solicito "Analisar progresso"
    Então vejo "Desenhar proposta de arquitetura" sinalizada como possível bloqueio

  Cenário: Notas insuficientes
    Dado que tenho apenas 1 nota nos últimos 14 dias
    Quando solicito "Analisar progresso"
    Então vejo "Registre mais notas para analisarmos seu progresso"
    E nenhuma chamada ao provedor de IA é feita

  Cenário: Marcar bloqueio como resolvido
    Dado que existe um bloqueio aberto em "Dar feedback difícil"
    Quando marco o bloqueio como resolvido
    Então ele deixa de aparecer na lista de bloqueios abertos
~~~

---

## RF-07 — Checklist de skills por fase

**Descrição:** Cada fase tem um checklist de skills. A IA avalia notas, tarefas concluídas e evidências para marcar cada skill como **dominada** ou **faltante**; o usuário pode sobrescrever manualmente.

**Regras**
- Status da skill: `missing` (padrão) | `in_progress` | `mastered`.
- Origem do status: `ai` | `user` | `evidence`.
- Marcação manual do usuário tem precedência sobre avaliação automática posterior (a IA pode sugerir, mas não sobrescreve decisão do usuário).
- A avaliação por IA só sugere `mastered` quando há evidência (tarefas concluídas, notas ou validação de link).
- Tipo da skill: `hard` (técnica) ou `soft` (comportamental); o checklist mostra os dois grupos.
- Cada skill pode ser ligada a tarefas da mesma fase. O **progresso individual** é derivado: tarefas `done` dividido pelas tarefas ligadas que não foram `skipped`, arredondado em número inteiro.
- Skill `mastered` mostra sempre 100%, mesmo com tarefas abertas: a decisão do usuário ou a evidência prevalece. Skill sem tarefas ligadas mostra 0%, ou 100% se `mastered`.

**Critérios de aceite**
- CA-07.1: Checklist exibe todas as skills da fase com status atual.
- CA-07.2: Avaliação por IA atualiza apenas skills cuja origem não é `user`.
- CA-07.3: Usuário pode alterar manualmente qualquer status.
- CA-07.4: Percentual de skills dominadas é exibido por fase.
- CA-07.5: Cada skill do checklist exibe uma barra de progresso individual com a porcentagem.
- CA-07.6: O progresso individual acompanha as tarefas ligadas e o status, conforme as regras acima.

~~~gherkin
# language: pt
Funcionalidade: RF-07 Checklist de skills por fase

  Contexto:
    Dado que a fase 1 aceita tem as skills "Comunicação com stakeholders", "Code review" e "Arquitetura de software"

  Cenário: IA avalia skills da fase
    Dado que concluí as tarefas relacionadas a "Code review"
    E registrei notas mostrando prática de code review
    Quando solicito a avaliação das skills da fase 1
    Então "Code review" é marcada como "dominada" pela IA
    E as skills sem evidência permanecem como "faltante" ou "em progresso"

  Cenário: Marcação manual prevalece
    Dado que marquei manualmente "Arquitetura de software" como "dominada"
    Quando a IA reavalia as skills da fase 1 e considera "Arquitetura de software" faltante
    Então "Arquitetura de software" continua "dominada"
    E vejo a sugestão da IA como recomendação, sem alterar meu status

  Cenário: Progresso individual da skill
    Dado que "Code review" está ligada a 4 tarefas e 3 estão concluídas
    Então vejo "75%" na barra de "Code review"
    Quando marco "Code review" como "dominada"
    Então vejo "100%" na barra de "Code review"

  Cenário: Percentual de domínio
    Dado que 1 de 3 skills da fase 1 está "dominada"
    Então vejo "33%" de skills dominadas na fase 1
~~~

---

## RF-08 — Validação de skill por evidência (link)

**Descrição:** O usuário cola um link de curso (certificado, página do curso) ou de projeto (repositório, deploy) para comprovar uma skill. A IA analisa o conteúdo acessível do link e retorna um veredito.

**Regras**
- Aceitar apenas URLs `https://` públicas. Bloquear IPs privados/locais, `localhost` e redirecionamentos para eles (proteção SSRF, RNF-05).
- Buscar conteúdo com limite de tamanho (≤ 2 MB) e tempo (≤ 10 s); extrair texto relevante (título, descrição, README).
- Veredito: `validated` | `partially_validated` | `rejected` | `unverifiable`, com justificativa e confiança (0–1).
- `validated` → skill passa a `mastered` com origem `evidence`, salvo se o usuário tiver definido status manual.
- Link inacessível (login, 404, bloqueio) → `unverifiable`, sem alterar a skill.

**Critérios de aceite**
- CA-08.1: URL inválida ou não https → erro de validação.
- CA-08.2: URL apontando para rede interna → rejeitada.
- CA-08.3: Evidência validada atualiza a skill e fica registrada com data e justificativa.
- CA-08.4: Evidência não verificável não altera o status da skill.

~~~gherkin
# language: pt
Funcionalidade: RF-08 Validação de skill por evidência

  Contexto:
    Dado que a fase 1 tem a skill "Arquitetura de software" como "faltante"
    E tenho uma chave de IA válida configurada

  Cenário: Projeto comprova a skill
    Quando envio o link "https://github.com/usuario/sistema-modular" como evidência de "Arquitetura de software"
    E a IA conclui que o projeto demonstra arquitetura modular bem documentada
    Então a evidência recebe o veredito "validada"
    E "Arquitetura de software" passa a "dominada" com origem "evidência"

  Cenário: Evidência parcial
    Quando envio um link de curso introdutório como evidência de "Arquitetura de software"
    E a IA conclui que o conteúdo cobre apenas conceitos básicos
    Então a evidência recebe o veredito "parcialmente validada"
    E "Arquitetura de software" passa a "em progresso"

  Cenário: Link inacessível
    Quando envio um link que exige login
    Então a evidência recebe o veredito "não verificável"
    E o status de "Arquitetura de software" não muda

  Esquema do Cenário: Links não permitidos
    Quando envio o link "<link>" como evidência
    Então vejo "Informe um link https público válido"
    E nenhuma requisição é feita ao endereço

    Exemplos:
      | link                      |
      | http://exemplo.com/curso  |
      | https://localhost/admin   |
      | https://192.168.0.10/x    |
      | ftp://exemplo.com/arquivo |
~~~

---

## RF-09 — Entrevista simulada com feedback

**Descrição:** A IA conduz uma entrevista técnica/comportamental para o cargo-alvo do roadmap, uma pergunta por vez, e ao final entrega feedback no estilo de um hiring manager.

**Regras**
- Configuração: fase de referência (opcional), tipo (`technical` | `behavioral` | `mixed`), nível (`junior` | `mid` | `senior` | `lead`), número de perguntas (3 a 15, padrão 5).
- A IA adapta a próxima pergunta com base nas respostas anteriores.
- Feedback por resposta: nota 1–5, pontos fortes, pontos a melhorar, resposta-modelo resumida.
- Feedback final: nota geral, recomendação (`strong_hire` | `hire` | `lean_hire` | `no_hire`), resumo, lacunas ligadas a skills do roadmap e plano de estudo sugerido.
- Sessão pode ser encerrada antes do fim; feedback final considera apenas perguntas respondidas.
- Sessões ficam salvas no histórico.

**Critérios de aceite**
- CA-09.1: A primeira pergunta é coerente com o cargo-alvo e o tipo escolhido.
- CA-09.2: Cada resposta recebe feedback individual.
- CA-09.3: Ao terminar, a sessão recebe feedback final estruturado.
- CA-09.4: Sessões de outro usuário não são acessíveis.

~~~gherkin
# language: pt
Funcionalidade: RF-09 Entrevista simulada com feedback

  Contexto:
    Dado que tenho um roadmap ativo para "Tech Lead"
    E tenho uma chave de IA válida configurada

  Cenário: Iniciar entrevista
    Quando inicio uma entrevista do tipo "mista", nível "lead", com 5 perguntas
    Então recebo a primeira pergunta relacionada ao cargo "Tech Lead"

  Cenário: Responder pergunta e receber feedback
    Dado que estou em uma entrevista em andamento
    Quando envio minha resposta para a pergunta atual
    Então recebo feedback com nota de 1 a 5, pontos fortes e pontos a melhorar
    E recebo a próxima pergunta

  Cenário: Finalizar entrevista com feedback de hiring manager
    Dado que respondi todas as 5 perguntas
    Quando a entrevista termina
    Então recebo uma nota geral e uma recomendação de contratação
    E recebo as lacunas identificadas ligadas às skills do meu roadmap
    E a sessão aparece no meu histórico

  Cenário: Encerrar entrevista antes do fim
    Dado que respondi 2 de 5 perguntas
    Quando encerro a entrevista
    Então recebo o feedback final considerando apenas as 2 respostas
    E a sessão fica com status "encerrada"
~~~

---

## RF-10 — Resumo de portfólio por fase

**Descrição:** Ao concluir uma fase, o usuário pode gerar um resumo do que foi construído/aprendido em dois formatos: **post para LinkedIn** e **seção para README do GitHub**.

**Regras**
- Disponível quando a fase está `completed` (permitir gerar antes como rascunho, com aviso).
- Fontes: tarefas concluídas, notas vinculadas, skills dominadas e evidências validadas.
- Formatos: `linkedin_post` (texto com quebras e até 5 hashtags) e `github_readme` (Markdown).
- O usuário pode editar, regenerar (com tom opcional: `professional`, `casual`, `technical`) e copiar.
- O app **não publica** em nenhuma rede; apenas gera o texto.
- Não inventar resultados: o resumo só cita itens existentes no roadmap/notas/evidências.

**Critérios de aceite**
- CA-10.1: Resumo gerado nos dois formatos.
- CA-10.2: Conteúdo referencia apenas tarefas, notas, skills e evidências do usuário.
- CA-10.3: Edições do usuário são salvas.
- CA-10.4: Botão copiar coloca o texto na área de transferência.

~~~gherkin
# language: pt
Funcionalidade: RF-10 Resumo de portfólio por fase

  Contexto:
    Dado que concluí a fase 1 do meu roadmap
    E tenho uma chave de IA válida configurada

  Cenário: Gerar resumo para LinkedIn
    Quando gero o resumo de portfólio da fase 1 no formato "post para LinkedIn"
    Então recebo um texto de post citando o que construí e aprendi na fase 1
    E posso copiar o texto

  Cenário: Gerar resumo para README do GitHub
    Quando gero o resumo de portfólio da fase 1 no formato "README do GitHub"
    Então recebo um texto em Markdown com seções e listas

  Cenário: Editar resumo gerado
    Dado que gerei um resumo da fase 1
    Quando edito o texto e salvo
    Então o resumo salvo contém minhas edições

  Cenário: Não publicar automaticamente
    Dado que gerei um resumo da fase 1
    Então o sistema não publica o resumo em nenhuma rede social
~~~

---

## RF-11 — Exportação e exclusão de dados da conta

**Descrição:** O usuário pode exportar todos os seus dados e excluir a conta (LGPD, RNF-11).

**Regras**
- Exportação em JSON contendo perfil, roadmaps, fases, tarefas, notas, skills, evidências (sem conteúdo sensível de chaves), entrevistas e resumos. **Nunca inclui a chave de API**, nem criptografada.
- Exclusão remove todos os dados do usuário, incluindo configurações de LLM, em até 30 dias (idealmente imediato); backups expiram conforme política.

**Critérios de aceite**
- CA-11.1: Exportação contém todos os dados do usuário e nenhuma chave de API.
- CA-11.2: Exclusão exige confirmação explícita (digitar o e-mail).
- CA-11.3: Após exclusão, login falha e dados não são recuperáveis pela aplicação.

~~~gherkin
# language: pt
Funcionalidade: RF-11 Exportação e exclusão de dados

  Contexto:
    Dado que estou autenticada

  Cenário: Exportar meus dados
    Quando solicito a exportação dos meus dados
    Então recebo um arquivo JSON com meus roadmaps, notas, skills, entrevistas e resumos
    E o arquivo não contém minha chave de API

  Cenário: Excluir minha conta
    Quando solicito a exclusão da minha conta
    E confirmo digitando meu e-mail
    Então minha conta e todos os meus dados são excluídos
    E não consigo mais fazer login
~~~

---

## RF-12 — Painel e primeiros passos

**Descrição:** Página inicial da área logada. Sem roadmap, guia a pessoa pelos primeiros passos; com roadmap, resume onde ela está e o que fazer agora. Define também o padrão de estado vazio das telas internas.

**Regras**
- Um único endpoint de leitura (`GET /painel`) devolve tudo o que a página precisa. Ele não chama o provedor de IA, então não gasta a chave do usuário.
- **Primeiros passos**, derivados dos dados, sem estado salvo: (1) chave de IA válida configurada (RF-02), (2) roadmap criado (RF-03), (3) primeira nota escrita (RF-05), (4) primeira entrevista concluída (RF-09). Os passos 3 e 4 ficam bloqueados enquanto não houver roadmap. A tela mostra "N de 4".
- **Sem roadmap:** mostra os primeiros passos, uma prévia de exemplo da estrutura do roadmap (identificada como exemplo) e o que abre depois dele.
- **Com roadmap ativo:** fase atual com progresso; cartões de bloqueios abertos, skills da fase e última entrevista; até 3 notas recentes; **Esta semana** (até 5 tarefas da fase em andamento, as em andamento primeiro, depois as a fazer, por ordem); **Constância** (quais dos últimos 7 dias têm nota); **Foco sugerido** (o bloqueio aberto de maior severidade, com link para ele).
- **Com roadmap em rascunho** (nenhuma fase aceita): em vez da fase atual, mostra o rascunho com link para revisar as fases.
- Constância e foco são só da própria pessoa: não há ranking nem compartilhamento. Gamificação pública continua fora de escopo ([01 §5](./01-VISION-AND-SCOPE.md#5-fora-de-escopo-do-mvp-v2--backlog)).
- **Estados vazios:** toda tela interna que lista ou resume dados tem um estado vazio com título, explicação de uma ou duas frases e uma ação principal ([11 §8](./11-VISUAL-IDENTITY.md#8-estados-vazios)).

**Critérios de aceite**
- CA-12.1: Conta sem roadmap vê os 4 passos com "N de 4"; os passos 3 e 4 aparecem bloqueados.
- CA-12.2: Um passo passa a concluído quando o dado correspondente passa a existir, sem ação manual.
- CA-12.3: Com roadmap ativo, o painel mostra a fase atual, o progresso e as tarefas da semana.
- CA-12.4: A constância mostra os dias com nota nos últimos 7 dias, só do próprio usuário.
- CA-12.5: O foco sugerido mostra o bloqueio aberto mais grave; sem bloqueios abertos, não aparece.
- CA-12.6: Abrir o painel não faz chamada ao provedor de IA.
- CA-12.7: Nenhum dado de outro usuário aparece no painel (RNF-09).

~~~gherkin
# language: pt
Funcionalidade: RF-12 Painel e primeiros passos

  Cenário: Conta nova sem roadmap
    Dado que estou autenticada, configurei minha chave de IA e ainda não tenho roadmap
    Quando abro o painel
    Então vejo "1 de 4" nos primeiros passos
    E o passo "Criar o seu roadmap" é a ação principal
    E os passos "primeira nota" e "entrevista simulada" aparecem bloqueados

  Cenário: Passo concluído automaticamente
    Dado que estou no painel sem roadmap
    Quando crio um roadmap
    E volto ao painel
    Então vejo "2 de 4" nos primeiros passos

  Cenário: Painel com roadmap ativo
    Dado que tenho um roadmap ativo com a fase 2 em andamento e 2 bloqueios abertos
    Quando abro o painel
    Então vejo a fase 2 com seu progresso
    E vejo até 5 tarefas em "Esta semana"
    E vejo o bloqueio mais grave em "Foco sugerido"
    E nenhuma chamada ao provedor de IA é feita
~~~

---

## RF-14 — Login com Google e GitHub

**Descrição:** A pessoa cria a conta e entra com o Google ou o GitHub, sem criar senha. Telas em [11 §6](./11-VISUAL-IDENTITY.md#6-layout-das-telas-públicas-login-e-cadastro).

**Regras**
- Os botões "Continuar com o Google" e "Continuar com o GitHub" aparecem no login e no cadastro.
- O app usa só o identificador da conta no provedor, o nome e o e-mail **verificado** por ele. Sem e-mail verificado, o acesso é recusado com orientação.
- No primeiro acesso, a conta só é criada depois do aceite da Política de Privacidade (RNF-11), com a data guardada, como no RF-01.
- Se o e-mail já tem conta, o provedor **não é ligado sozinho**: a pessoa digita a senha da conta uma vez para ligar. As tentativas contam para o bloqueio do RF-01.
- Nos acessos seguintes, a conta é achada pelo identificador do provedor, não pelo e-mail, que pode mudar lá.
- Conta criada por provedor nasce sem senha e com o e-mail confirmado. Ela pode criar uma senha depois pela recuperação (RF-15).
- O código de acesso do provedor serve só para o login: não é guardado, não é logado e não dá acesso a repositórios.
- A sessão é a mesma do RF-01.

**Critérios de aceite**
- CA-14.1: O primeiro acesso sem aceite da política não cria conta.
- CA-14.2: E-mail que já tem conta só é ligado ao provedor depois da senha certa.
- CA-14.3: Uma conta ligada entra pelo provedor e pela senha, e vê os mesmos dados.
- CA-14.4: Resposta do provedor sem e-mail verificado, adulterada ou repetida é recusada, e nenhuma sessão é criada.
- CA-14.5: Cancelar no provedor volta ao login, sem criar conta.
- CA-14.6: Nenhum código ou token do provedor aparece em log ou no banco.

~~~gherkin
# language: pt
Funcionalidade: RF-14 Login com Google e GitHub

  Cenário: Primeiro acesso com o Google
    Dado que não existe usuário com o e-mail "ana@example.com"
    Quando continuo com o Google usando "ana@example.com"
    E aceito a Política de Privacidade
    Então minha conta é criada com o e-mail confirmado
    E sou direcionada para o painel, com o tour aberto (RF-16)

  Cenário: E-mail que já tem conta
    Dado que já existe usuário com senha e o e-mail "ana@example.com"
    Quando continuo com o Google usando "ana@example.com"
    Então vejo "Este e-mail já tem conta"
    E o Google só é ligado depois que digito a senha certa
~~~

---

## RF-15 — Recuperação de senha e confirmação de e-mail

**Descrição:** A pessoa cria uma nova senha por um link enviado ao e-mail e confirma que o e-mail da conta é dela.

**Regras**
- Pedir a recuperação mostra sempre a mesma mensagem, com ou sem conta, para não revelar quais e-mails existem.
- O link de nova senha vale por 1 hora, funciona uma vez, e pedir outro invalida o anterior. O banco guarda só o hash do código do link.
- A nova senha segue as regras do RF-01. Trocar a senha encerra todas as sessões da conta, zera o bloqueio de login e confirma o e-mail.
- O cadastro com senha envia um link de confirmação, válido por 24 horas. Sem confirmar, o app funciona normalmente e o painel mostra um aviso com "Reenviar link" e "Agora não".
- Cada e-mail recebe no máximo 3 mensagens de cada tipo por hora. Acima disso, a tela mostra a mesma mensagem e nada é enviado.
- Falha do serviço de e-mail não impede o cadastro.

**Critérios de aceite**
- CA-15.1: E-mail com conta e sem conta recebem a mesma resposta ao pedir a recuperação.
- CA-15.2: Link vencido, já usado ou substituído não troca a senha e oferece pedir outro.
- CA-15.3: Depois da troca, a senha antiga e as sessões antigas não dão mais acesso.
- CA-15.4: Quem não confirmou o e-mail usa o app e vê o aviso no painel; depois de confirmar, o aviso some.
- CA-15.5: O quarto pedido em uma hora não envia mensagem.
- CA-15.6: O código do link não aparece em log.

~~~gherkin
# language: pt
Funcionalidade: RF-15 Recuperação de senha e confirmação de e-mail

  Cenário: Criar nova senha
    Dado que pedi a recuperação de "ana@example.com" há 10 minutos
    Quando abro o link e salvo uma senha válida
    Então vejo "Senha trocada"
    E entro só com a nova senha

  Cenário: Link vencido
    Dado que pedi a recuperação há mais de 1 hora
    Quando abro o link
    Então vejo "Este link não vale mais"
    E posso pedir outro link
~~~

---

## RF-16 — Tour guiado

**Descrição:** Um passeio curto que escurece a tela, destaca um item por vez e explica para que ele serve. Desenho em [11 §9](./11-VISUAL-IDENTITY.md#9-tour-guiado).

**Regras**
- **Tour geral:** abre sozinho na primeira vez que a pessoa entra no painel, uma única vez. Quem já tem roadmap não recebe a abertura automática.
- O tour conta como visto quando a pessoa conclui, pula ou fecha. A data fica guardada na conta, então ele não abre de novo em outro aparelho.
- Enquanto a pessoa não tem roadmap, o painel mostra "Fazer o tour", para rever quando quiser.
- São uma abertura e 8 passos, nesta ordem: Roadmap, Diário, Bloqueios, Skills, Entrevistas, Portfólio, Chave de IA e "Comece por aqui", que leva a conectar a chave.
- **Tour da tela:** os estados vazios de Roadmap, Diário, Bloqueios, Skills, Entrevistas e Portfólio têm o botão "Como funciona", com 2 ou 3 passos sobre aquela tela. Ele nunca abre sozinho.
- Todo passo permite avançar, voltar (menos no primeiro) e pular. As setas do teclado avançam e voltam, e Esc fecha.
- O tour só explica: não cria dados e não chama o provedor de IA.

**Critérios de aceite**
- CA-16.1: No primeiro acesso, o painel abre com o tour; depois de concluir, pular ou fechar, ele não abre mais sozinho, nem em outro aparelho.
- CA-16.2: "Fazer o tour" e "Como funciona" abrem o tour a qualquer momento, mesmo depois de visto.
- CA-16.3: O último passo do tour geral leva à configuração da chave de IA.
- CA-16.4: Com o tour aberto, o foco do teclado fica dentro dele; ao fechar, volta para o botão que o abriu ou, na abertura automática, para o conteúdo do painel.
- CA-16.5: Com movimento reduzido no sistema, os passos trocam sem deslocamento.

~~~gherkin
# language: pt
Funcionalidade: RF-16 Tour guiado

  Cenário: Primeiro acesso
    Dado que acabei de criar a conta
    Quando entro no painel pela primeira vez
    Então o tour abre em "Conheça a plataforma"

  Cenário: Tour pulado
    Dado que o tour abriu no meu primeiro acesso
    Quando escolho "Agora não"
    E entro de novo no painel
    Então o tour não abre sozinho
    E posso abrir pelo botão "Fazer o tour"
~~~

---

## RF-17 — Notificações e toasts

**Descrição:** O app avisa de dois jeitos. O **toast** responde ao que a pessoa acabou de fazer. A **notificação** conta o que aconteceu quando ela não estava olhando e fica guardada. Desenho em [11 §10](./11-VISUAL-IDENTITY.md#10-notificações-e-toasts).

**Eventos**

| Evento | Origem | Toast | Notificação | E-mail | Texto |
|---|---|---|---|---|---|
| Nota salva ou editada | RF-05 | Sim | Não | Não | Nota salva |
| Nota excluída | RF-05 | Sim | Não | Não | Nota excluída, com "Desfazer" |
| Status de skill mudado pela pessoa | RF-07 | Sim | Não | Não | Status salvo, com "Desfazer" |
| Fase editada | RF-04 | Sim | Não | Não | Fase atualizada |
| Texto do portfólio copiado ou salvo | RF-10 | Sim | Não | Não | Texto copiado / Texto salvo |
| Chave salva ou removida | RF-02 | Sim | Não | Não | Chave validada e salva / Chave removida |
| Dados exportados | RF-11 | Sim | Não | Não | Preparando o arquivo…, depois Arquivo pronto |
| Falha ao salvar ou sem conexão | Todos | Sim | Não | Não | A nota não foi salva, com "Tentar de novo" |
| Roadmap pronto com a pessoa em outra tela | RF-03 | Não | Sim | Opcional | O seu rascunho está pronto |
| Dúvida repetida encontrada nas notas | RF-06 | Não | Sim | Opcional | A mesma dúvida apareceu em 3 notas |
| Link validado | RF-08 | Não | Sim | Opcional | Link validado para Eventos assíncronos |
| Chave recusada ou no limite de uso | RF-02 | Não | Sim | Sim | A sua chave atingiu o limite de uso |
| Fase perto do fim do prazo | RF-04 | Não | Sim | Opcional | Faltam 3 semanas para o fim da fase 2 |
| Fase concluída | RF-10 | Não | Sim | Opcional | O texto da fase 1 já pode ser gerado |
| 3 dias sem nota | RF-05 | Não | Opcional | Opcional | Que tal escrever a nota de hoje? |
| Senha trocada | RF-15 | Não | Sim | Sim | A sua senha foi trocada |

"Sim" vem ligado e "Opcional" vem desligado; os dois mudam nas preferências, menos a senha trocada, que é sempre enviada.

**Regras dos toasts**
- Confirmação some em 5 segundos; com ação, em 8. Erro fica até a pessoa agir ou fechar. "Em andamento" fica até terminar e vira o resultado no mesmo lugar.
- O tempo para de contar com o mouse em cima ou com o foco do teclado dentro. Esc fecha.
- No máximo 3 ao mesmo tempo: o mais antigo sai primeiro, e os erros ficam.
- "Desfazer" devolve o dado como estava, com os vínculos.
- Erro de campo aparece ao lado do campo, nunca em toast. Falha ao salvar nunca apaga o que a pessoa escreveu.

**Regras das notificações**
- O item "Notificações" do menu mostra quantas não foram lidas e abre um painel com as mais recentes. "Ver todas" leva à página com a lista completa, paginada, da mais nova para a mais antiga, com o filtro "Não lidas".
- Abrir uma notificação leva à tela do assunto e a marca como lida. "Marcar todas como lidas" pode ser desfeito.
- Se a pessoa já está vendo o resultado na tela, a notificação nasce lida.
- O mesmo acontecimento não repete aviso: um por bloqueio, por link e por fase em cada evento. Para a chave, um aviso por problema, até ela voltar a funcionar ou ser trocada.
- **Prazo da fase:** conta a partir do aceite, pela duração estimada. O aviso sai quando resta um quarto do prazo, arredondado para cima em semanas. Fase sem duração estimada não gera aviso.
- **Lembrete do diário:** um por período sem notas, só para quem tem roadmap ativo.
- **Roadmap em outra tela:** trocar de tela dentro do app não cancela a geração. Fechar a aba cancela ([ADR-0005](./adr/0005-progresso-da-geracao.md)).
- Notificações são apagadas depois de 90 dias.
- Criar notificação não chama o provedor de IA.

**Preferências**
- Em Conta e dados, a pessoa liga ou desliga cada grupo no app e no e-mail: Bloqueios e skills, Fases do roadmap, Chave de IA e Lembrete do diário. Segurança da conta fica sempre ligada.
- Desligar um grupo vale para os próximos avisos; os que já chegaram continuam na lista.
- Só vai e-mail opcional para endereço confirmado (RF-15), e todo e-mail opcional tem link para as preferências. Nenhum e-mail leva trecho de nota, texto de vaga ou chave.

**Critérios de aceite**
- CA-17.1: Cada evento da tabela gera só os avisos marcados nela, respeitadas as preferências.
- CA-17.2: Desfazer a exclusão de uma nota devolve texto, data e vínculos.
- CA-17.3: Um toast de erro não some sozinho, e "Tentar de novo" repete a ação sem duplicar dados.
- CA-17.4: O contador do menu mostra o número de não lidas e some quando é zero.
- CA-17.5: Repetir a verificação do mesmo acontecimento não cria outra notificação.
- CA-17.6: Com um grupo desligado, o evento dele não cria notificação nem e-mail; a troca de senha avisa sempre.
- CA-17.7: Nenhuma notificação de outro usuário aparece na lista nem no contador (RNF-09).
- CA-17.8: Toasts são anunciados por leitor de tela, e o foco não sai de onde a pessoa está quando eles aparecem.

~~~gherkin
# language: pt
Funcionalidade: RF-17 Notificações e toasts

  Cenário: Desfazer a exclusão de uma nota
    Dado que tenho uma nota vinculada à tarefa "Conduzir 1:1 com o time"
    Quando excluo a nota
    E escolho "Desfazer" no aviso
    Então a nota volta ao diário com o mesmo texto e a mesma tarefa

  Cenário: Falha ao salvar
    Dado que escrevi uma nota e estou sem conexão
    Quando tento salvar
    Então vejo "A nota não foi salva" com "Tentar de novo"
    E o texto continua na tela

  Cenário: Chave no limite de uso
    Dado que a minha chave atingiu o limite do provedor
    Quando duas análises seguidas falham por esse motivo
    Então recebo uma única notificação sobre a chave

  Cenário: Grupo desligado
    Dado que desliguei "Bloqueios e skills" no app e no e-mail
    Quando a análise automática encontra uma dúvida repetida
    Então nenhuma notificação é criada
    E o bloqueio aparece na tela de Bloqueios
~~~
