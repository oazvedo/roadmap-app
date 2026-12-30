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
| RF-13 | Navegação e menu lateral | Must | Proposto |
| RF-14 | Login com Google e GitHub | Must | Proposto |
| RF-15 | Recuperação de senha e confirmação de e-mail | Must | Proposto |
| RF-16 | Tour guiado | Should | Proposto |
| RF-17 | Notificações e toasts | Should | Proposto |
| RF-18 | Perfil | Should | Proposto |
| RF-19 | Exclusão de roadmap | Must | Proposto |

---

## RF-01 — Cadastro e autenticação

**Descrição:** O usuário cria uma conta com e-mail e senha e acessa apenas os próprios dados. O login com Google e GitHub está no [RF-14](#rf-14--login-com-google-e-github), e a recuperação de senha, no [RF-15](#rf-15--recuperação-de-senha-e-confirmação-de-e-mail). Decisões técnicas em [ADR-0006](./adr/0006-autenticacao-e-sessao.md); telas em [11 §6](./11-VISUAL-IDENTITY.md#6-layout-das-telas-públicas-login-e-cadastro).

**Regras**
- E-mail único, armazenado sem espaços nas pontas e em minúsculas.
- Senha com no mínimo 10 e no máximo 128 caracteres, armazenada com hash Argon2id.
- Após 5 tentativas falhas para o mesmo e-mail em 15 minutos, bloquear novas tentativas desse e-mail por 15 minutos, mesmo com a senha certa.
- Login com e-mail inexistente ou senha errada mostra a mesma mensagem ("E-mail ou senha incorretos."), para não revelar quais e-mails têm conta.
- O cadastro exige aceite da Política de Privacidade (RNF-11); a data do aceite é guardada.
- O app é só para maiores de 18 anos. O cadastro exige a confirmação "Tenho 18 anos ou mais", separada do aceite da política; a data da confirmação é guardada. A data de nascimento não é pedida.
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
- CA-01.8: Cadastro sem a confirmação de 18 anos ou mais é recusado e nenhuma conta é criada.

~~~gherkin
# language: pt
Funcionalidade: RF-01 Cadastro e autenticação

  Cenário: Cadastro com sucesso
    Dado que não existe usuário com o e-mail "ana@example.com"
    Quando eu me cadastro com "ana@example.com" e uma senha válida
    Então minha conta é criada
    E sou direcionada para o painel, com o tour aberto (RF-16)

  Cenário: Cadastro sem confirmar a idade
    Dado que preenchi o e-mail e a senha e aceitei a Política de Privacidade
    Quando tento criar a conta sem marcar "Tenho 18 anos ou mais"
    Então vejo "Para criar a conta, confirme que você tem 18 anos ou mais."
    E nenhuma conta é criada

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
| Google (Gemini) | `gemini` | Compatível com API OpenAI; tem plano gratuito para alguns modelos |
| Compatível com OpenAI | `openai_compatible` | URL base informada pelo usuário (ex.: gateways, modelos locais expostos) |

**Regras**
- O teste de chave faz uma chamada mínima ao provedor (ex.: listar modelos ou gerar 1 token).
- A chave só é salva se o teste passar, ou se o usuário confirmar salvar mesmo com falha temporária (rate limit/timeout). Chave inválida nunca é salva.
- Depois de salva, a chave é exibida apenas mascarada: prefixo curto + `••••` + últimos 4 caracteres (ex.: `sk-ant-••••7f3a`).
- O usuário pode trocar (rotacionar) ou remover a chave a qualquer momento.
- Sem chave válida, as funções de IA ficam bloqueadas com CTA para configurar. A conversa do roadmap é a exceção: ela abre sem chave e só a pede na hora de gerar (RF-03).
- O modelo é opcional: sem ele, o app usa o modelo padrão do provedor. No compatível com OpenAI ele é obrigatório, porque não há padrão.
- A escolha do provedor mostra a logo de cada um e diz que o Gemini tem plano gratuito. Enquanto ele estiver escolhido, a tela avisa antes de salvar: "No plano gratuito, o Google usa o que você envia para melhorar os produtos dele. O limite de uso também é menor. Pessoas do Google podem ler esse conteúdo, então não escreva dados pessoais nem segredos da empresa. É preciso ter 18 anos ou mais." O app não sabe qual é o plano da pessoa, então o aviso não depende disso.
- O app não informa quantas chamadas o plano gratuito permite, porque o Google muda esse número. Ao atingir o limite, vale o tratamento do RNF-14.

**Critérios de aceite**
- CA-02.1: Chave válida → teste retorna sucesso e a chave é salva criptografada.
- CA-02.2: Chave inválida/não autorizada → mensagem "Chave inválida ou sem permissão" e nada é salvo.
- CA-02.3: Rate limit ou cota excedida → mensagem específica, distinta de chave inválida.
- CA-02.4: Após salvar, nenhuma resposta da API contém a chave em texto puro.
- CA-02.5: Rotação substitui a chave antiga; a antiga não pode mais ser usada pelo sistema.
- CA-02.6: Remoção apaga o material criptografado e desativa as funções de IA.
- CA-02.7: A chave nunca aparece em logs, mensagens de erro ou telemetria.
- CA-02.8: Com o Gemini escolhido, o aviso sobre o uso dos dados no plano gratuito aparece antes de salvar; com os outros provedores, não aparece.
- CA-02.9: Uma chave do Gemini é testada e salva sem a pessoa informar a URL base.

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

  Cenário: Aviso do plano gratuito
    Quando escolho o provedor "Google (Gemini)"
    Então vejo que o Google usa os dados do plano gratuito para melhorar os produtos dele
    Quando escolho o provedor "Anthropic"
    Então não vejo mais esse aviso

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
    Quando tento iniciar uma entrevista simulada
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
| Texto da vaga | Não | 100 a 8.000 caracteres |

**Fluxo de entrada (conversa)**
- A interface é uma conversa em etapas, não um formulário: a IA pergunta primeiro o **cargo atual**, depois o **cargo-alvo**.
- Em seguida oferece a etapa opcional "Quer detalhar?" com os demais campos (anos de experiência, stack, horas por semana, prazo, objetivos e observações). A pessoa pode pular e ir direto à geração.
- Com o perfil preenchido (RF-18), o cargo atual, os anos, as horas e a stack já vêm respondidos, e a pessoa pode mudar cada um.
- As mesmas validações da tabela acima valem em cada resposta; uma resposta inválida mostra o erro e repete a pergunta, sem chamar o provedor de IA.
- A pergunta do cargo atual oferece os atalhos "Sou estudante" e "Busco o primeiro emprego". Eles só preenchem a resposta, que continua editável.
- A pergunta do cargo-alvo oferece "Tenho uma vaga", que abre um campo para colar o texto da vaga. O cargo-alvo continua obrigatório, e a pessoa pode remover a vaga antes de gerar.
- Durante a geração, o progresso mostra etapas nomeadas e um percentual: pesquisando o que o cargo-alvo exige, mapeando tópicos de estudo, levantando skills técnicas, levantando soft skills e organizando em etapas.
- **Chave no fim:** a conversa abre sem chave de IA. Se não houver chave válida quando a pessoa pedir a geração, a conversa mostra "Já tenho o que preciso. Para montar as fases, falta a sua chave de IA.", com "Conectar a chave de IA" e "Mudar as respostas". Quem já tem chave válida não vê esse passo.
- Depois de salvar a chave, "Montar o roadmap" gera com as respostas dadas, sem repetir perguntas. A geração nunca começa sozinha.
- **Respostas guardadas:** as respostas, inclusive o texto da vaga, ficam no navegador da pessoa, separadas por conta, e a conversa volta de onde parou. Elas são apagadas quando o roadmap é criado, quando a pessoa sai da conta ou depois de 7 dias. A chave de IA nunca é guardada no navegador.

**Regras**
- O roadmap é criado com status `draft`; as fases nascem com status `proposed`.
- Saída do LLM em JSON validado contra schema (RNF-13). Se inválida, 1 retry automático com instrução de correção; se falhar de novo, erro amigável.
- Entre 3 e 8 fases; cada fase com 3 a 5 tópicos, 9 a 15 tarefas e 3 a 12 skills, com pelo menos 1 skill comportamental (`soft`).
- **Tópico:** tem um nome e uma frase de até 160 caracteres que explica o assunto para quem nunca ouviu falar dele.
- **Tarefa:** pertence a um tópico da fase, tem um tipo e uma descrição de até 300 caracteres que diz o que entregar.
- **Passos:** o tipo da tarefa define a coluna dela na tela (RF-04). Cada tópico tem pelo menos uma tarefa em cada passo:

| Passo | Para quê | Tipos |
|---|---|---|
| Entender | Aprender o conceito | `study`, `reading` |
| Praticar | Fazer com as próprias mãos | `practice`, `project`, `leadership`, `other` |
| Mostrar | Explicar, apresentar ou receber retorno | `share` |
- Progresso exibido durante a geração (streaming/etapas), com limite de tempo (RNF-06).
- O usuário pode ter vários roadmaps, mas apenas um `active` por vez.
- **Vaga:** as fases priorizam os requisitos da vaga que a pessoa ainda não domina, segundo o cargo atual, a stack e as observações. O texto é tratado como dado, nunca como instrução (RNF-05). Ele fica guardado no roadmap, que mostra "Feito a partir de uma vaga" e deixa ler o que foi colado.
- A vaga entra só como texto colado: o app não abre links de vagas nem busca vagas.
- **Estudante ou primeiro emprego:** quando o cargo atual indica que a pessoa ainda não trabalha na área, o roadmap parte dos fundamentos, inclui pelo menos um projeto de portfólio e a preparação para o processo seletivo, e não traz tarefas que dependam de ter time, empresa ou colegas de trabalho.

**Critérios de aceite**
- CA-03.1: Com entradas válidas e chave válida, um roadmap `draft` é criado com fases, tarefas e skills.
- CA-03.2: Cargo-alvo vazio → erro de validação, sem chamada ao LLM.
- CA-03.3: Durante a geração, a UI mostra estado de progresso.
- CA-03.4: Saída inválida após retry → mensagem de erro e nenhum roadmap parcial salvo.
- CA-03.5: Timeout → usuário pode tentar de novo sem perder as entradas preenchidas.
- CA-03.6: A conversa pergunta o cargo atual e depois o cargo-alvo, nessa ordem.
- CA-03.7: A etapa de detalhes é opcional: pular leva direto à geração.
- CA-03.8: Cada fase gerada traz tópicos, tarefas e skills, com pelo menos uma skill comportamental.
- CA-03.16: Cada tópico gerado traz uma frase que o explica e pelo menos uma tarefa de Entender, uma de Praticar e uma de Mostrar.
- CA-03.17: Tarefa sem descrição ou ligada a um tópico que não existe na fase é saída inválida e segue a regra do retry.
- CA-03.9: Com uma vaga colada, os requisitos dela aparecem em tópicos, tarefas ou skills do roadmap, e o texto fica disponível para leitura.
- CA-03.10: Vaga com menos de 100 ou mais de 8.000 caracteres → erro de validação, sem chamada ao LLM e sem perder o texto.
- CA-03.11: Instruções escritas dentro da vaga não mudam o formato nem as regras do roadmap.
- CA-03.12: Para estudante ou primeiro emprego, há pelo menos um projeto de portfólio e nenhuma tarefa depende de já trabalhar na área.
- CA-03.13: Sem chave válida, a pessoa responde a conversa inteira, e a chave só é pedida ao gerar, sem chamada ao LLM.
- CA-03.14: Depois de salvar a chave, "Montar o roadmap" gera com as respostas dadas antes, sem perguntar de novo.
- CA-03.15: Sair da conversa e voltar no mesmo navegador mantém as respostas; criar o roadmap ou sair da conta as apaga.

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
    E cada tópico tem uma frase e tarefas de Entender, Praticar e Mostrar
    E todas as fases estão com status "proposta"

  Cenário: Conversa em etapas
    Quando abro a geração de roadmap
    Então a IA pergunta "qual é o seu cargo atual?"
    E depois de eu responder, pergunta qual cargo quero alcançar
    E depois de eu responder, oferece detalhar com campos opcionais
    E posso pular os detalhes e iniciar a geração

  Cenário: Chave pedida só na hora de gerar
    Dado que removi minha chave de IA
    E respondi o cargo atual "Desenvolvedor Pleno" e o cargo-alvo "Tech Lead"
    Quando solicito a geração do roadmap
    Então vejo que falta a minha chave de IA
    E nenhuma chamada ao provedor de IA é feita
    Quando salvo uma chave válida
    E escolho "Montar o roadmap"
    Então o roadmap é gerado para "Tech Lead" sem repetir as perguntas

  Cenário: Roadmap a partir de uma vaga
    Dado que informo o cargo atual "Desenvolvedor Júnior" e o cargo-alvo "Desenvolvedor Backend Pleno"
    E colo o texto de uma vaga que pede "PostgreSQL" e "mensageria"
    Quando solicito a geração do roadmap
    Então "PostgreSQL" e "mensageria" aparecem nos tópicos, tarefas ou skills
    E o roadmap mostra "Feito a partir de uma vaga"

  Cenário: Texto da vaga curto demais
    Dado que colo uma vaga com 40 caracteres
    Quando solicito a geração do roadmap
    Então vejo "Cole o texto completo da vaga, com pelo menos 100 caracteres"
    E nenhuma chamada ao provedor de IA é feita

  Cenário: Estudante em busca de estágio
    Dado que escolho o atalho "Sou estudante"
    E informo o cargo-alvo "Estágio em desenvolvimento web"
    Quando solicito a geração do roadmap
    Então o roadmap começa pelos fundamentos
    E tem pelo menos um projeto de portfólio
    E nenhuma tarefa pede um time ou uma empresa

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
- Tarefas de uma fase aceita podem ser concluídas, dispensadas e reabertas até a fase ser concluída. A primeira concluída ou dispensada leva a fase a `in_progress`.
- Concluir a última fase muda o roadmap para `completed`.
- Só há um roadmap ativo. Aceitar a primeira fase de outro arquiva o ativo, depois de a pessoa confirmar.
- Para apagar um roadmap, ver [RF-19](#rf-19--exclusão-de-roadmap).
- Fase rejeitada bloqueia o aceite das seguintes até ser regenerada ou escrita pela pessoa. Fase aceita não é regenerada, só editada.
- Ao editar, a fase tem de 1 item até o máximo do RF-03 em tópicos, tarefas e skills. A pessoa muda o nome e a frase do tópico, e o título e o tipo da tarefa, escolhido entre Entender, Praticar e Mostrar. Um tópico precisa de pelo menos 1 tarefa, mas não das três colunas.
- Mudar o passo grava `study`, `practice` ou `share`. Quem não muda o passo mantém o tipo original.
- **Título:** o topo do roadmap mostra só o cargo atual e o cargo-alvo ("Dev pleno para Tech Lead"). O que a pessoa escreveu a mais nessas respostas fica guardado e vai para a IA, mas não aparece no título. Se não der para separar o cargo, aparece o texto como veio.
- **Uma fase por vez:** a tela abre na fase atual, e a pessoa troca de fase no topo, onde cada uma informa o seu estado. Sem fase atual, abre na próxima a aceitar.
- **Mapa da fase:** cada tópico é um degrau, e cada tarefa é um ponto com o ícone do seu passo. Dentro do tópico, a ordem é Entender, Praticar e Mostrar. O mapa mostra as tarefas feitas, a atual e quantas faltam em cada tópico.
- **Tópico aberto:** abaixo do mapa ficam o nome, a frase e as três colunas do tópico escolhido. Escolher um ponto ou um nome no mapa abre o tópico; a tela começa no tópico da tarefa atual, com ela aberta. Coluna vazia mostra "Nada aqui neste assunto.".
- **Tarefa atual:** a primeira tarefa a fazer, na ordem do mapa.
- **Fim do tópico:** quando não resta tarefa a fazer no tópico, aparece "Ir para" com o nome do próximo.
- **Outras tarefas:** tarefas sem tópico ficam num último degrau com esse nome. É o caso das sugestões da IA e das fases criadas antes desta regra, que continuam como estão até a pessoa editar ou regenerar. Nas fases antigas, os tópicos sem tarefa aparecem listados junto das skills.
- **Resumo da fase:** depois das colunas ficam o objetivo, em "No fim da fase N, você consegue", as skills e as soft skills, em grupos separados.
- **Antes do aceite:** a próxima fase a aceitar mostra também o mapa e as suas tarefas, com as opcionais identificadas. As ações de aceitar, editar, pedir outra versão e rejeitar ficam entre o mapa e as colunas.
- **Fase atual:** a primeira fase aceita que ainda não foi concluída.
- **Detalhe da tarefa:** a tarefa abre no próprio roadmap, com as notas vinculadas (RF-05). A descrição aparece junto; nas tarefas antigas, que não têm descrição, só as notas.
- **No celular:** o mapa ocupa a tela, e a tarefa abre em tela própria, com as outras tarefas do tópico no topo. Não há colunas: o passo aparece no ícone e no texto. Na tarefa de uma fase aceita, a pessoa escreve uma nota já vinculada a ela, sem ir ao diário ([11 §7.3](./11-VISUAL-IDENTITY.md#73-mapa-do-roadmap)).
- **Fim da fase:** "Concluir fase" aparece quando não resta tarefa obrigatória em aberto. Tarefa opcional em aberto não impede. Concluir não pode ser desfeito. Depois, a tela oferece gerar o texto do portfólio (RF-10) e ir para a próxima fase, para revisar ou começar.

**Prazo da fase**
- O prazo começa quando a fase vira a atual, no aceite dela ou na conclusão da anterior, o que vier por último. Ele termina depois das semanas estimadas. A fase atual mostra "Termina em dd/mm/aaaa".
- **"Ajustar datas"**, só na fase atual: a pessoa escolhe de 1 a 52 semanas inteiras, contadas a partir de hoje, e vê as novas datas do fim da fase e do roadmap antes de salvar. As fases seguintes andam junto.
- O ajuste muda só as datas: tarefas e progresso ficam iguais, e a IA não é chamada. Pode ser desfeito pelo toast.
- Fase sem duração estimada não tem prazo até a pessoa ajustar as datas.
- Passar do prazo não bloqueia nada nem muda o status da fase. O painel pergunta o que fazer (RF-12).

**Tarefas vindas de conselhos da IA**
- As sugestões de um bloqueio (RF-06) e os itens do plano de estudo da entrevista (RF-09) têm "Adicionar às tarefas". A tarefa entra no fim da fase atual, em "Outras tarefas", com o texto da sugestão, e não chama a IA.
- Ela entra como **opcional**, com o rótulo "Sugestão da IA, opcional", para não impedir a conclusão da fase.
- A mesma sugestão entra uma vez só. Depois de adicionada, a tela mostra "Está nas tarefas", com "Desfazer" enquanto a tarefa estiver a fazer e sem notas.
- Vale o máximo de 15 tarefas por fase. Com a fase cheia, ou sem fase atual, a ação fica desativada e a tela explica por quê.

**Critérios de aceite**
- CA-04.1: Aceitar fase muda seu status para `accepted`.
- CA-04.2: Aceitar a primeira fase ativa o roadmap.
- CA-04.3: Edições do usuário são persistidas e não são sobrescritas pela IA sem ação explícita.
- CA-04.4: Regenerar fase substitui apenas aquela fase e mantém as demais.
- CA-04.5: Não é possível aceitar a fase N+1 se a fase N não estiver aceita.
- CA-04.6: A fase exibe o mapa dos tópicos, e as skills técnicas e soft skills em grupos separados.
- CA-04.7: A próxima fase a aceitar mostra suas tarefas antes do aceite.
- CA-04.8: Com todas as tarefas obrigatórias concluídas ou dispensadas, "Concluir fase" aparece, mesmo com tarefa opcional em aberto.
- CA-04.9: Depois de concluir, a tela oferece o texto do portfólio e a próxima fase; na última fase, só o texto.
- CA-04.10: Ajustar as datas muda o fim da fase atual e das seguintes, sem alterar tarefas e sem chamada ao LLM; "Desfazer" devolve as datas anteriores.
- CA-04.11: Tarefa vinda de um conselho entra na fase atual como opcional, e repetir a ação não cria outra.
- CA-04.12: Com 15 tarefas na fase ou sem fase atual, não é possível adicionar uma sugestão, nem pela API.
- CA-04.13: A tela abre na fase atual, no tópico da tarefa atual, com a frase do tópico e as três colunas; no celular, sem as colunas.
- CA-04.14: Escolher um ponto do mapa abre o tópico e a tarefa dele, com o mouse, o toque e o teclado.
- CA-04.15: Marcar uma tarefa avança o mapa e atualiza a contagem do tópico, sem recarregar a tela.
- CA-04.16: Fase criada antes desta regra abre sem erro, com as tarefas em "Outras tarefas" e os tópicos listados.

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

  Cenário: Estudar um tópico pelo mapa
    Dado que a fase 1 é a atual
    E o tópico "Revisão de código" tem 1 tarefa de Entender, 2 de Praticar e 1 de Mostrar
    Quando escolho "Revisão de código" no mapa
    Então vejo a frase que explica o tópico
    E vejo as tarefas nas colunas "Entender", "Praticar" e "Mostrar"
    Quando concluo as 4 tarefas
    Então o tópico aparece como "Feito" no mapa
    E posso ir para o próximo tópico

  Cenário: Abrir uma fase antiga
    Dado que a fase 1 foi criada antes de as tarefas terem tópico
    Quando abro o roadmap
    Então vejo as tarefas em "Outras tarefas"
    E nenhuma tarefa ou progresso foi perdido

  Cenário: Concluir a fase
    Dado que a fase 1 é a atual e só tem uma tarefa opcional em aberto
    Quando concluo a fase 1
    Então a fase 1 fica com status "concluída"
    E posso gerar o texto do portfólio da fase 1
    E posso ir para a fase 2

  Cenário: Ajustar as datas
    Dado que hoje é 14/01/2027 e a fase 1 é a atual
    Quando ajusto o prazo para 5 semanas
    Então a fase 1 termina em 18/02/2027
    E as fases seguintes andam junto
    E nenhuma tarefa muda
    E nenhuma chamada ao provedor de IA é feita

  Cenário: Adicionar um conselho às tarefas
    Dado que a fase 1 é a atual
    E um bloqueio sugere "Ensaiar o feedback com alguém de confiança"
    Quando adiciono a sugestão às tarefas
    Então ela aparece em "Outras tarefas", no fim da fase 1, como opcional
    E a sugestão mostra "Está nas tarefas"
~~~

---

## RF-05 — Notas diárias vinculadas a tarefas

**Descrição:** O usuário registra notas de progresso (o que fez, dúvidas, dificuldades) e pode vinculá-las a uma ou mais tarefas do roadmap, ou marcá-las como concluídas.

**Regras**
- Nota com 1 a 5.000 caracteres; data da nota padrão = hoje, editável.
- Uma nota pode estar vinculada a 0..N tarefas do próprio usuário.
- Marcar tarefa como concluída atualiza o progresso da fase.
- Notas podem ser editadas e excluídas pelo autor.
- **Nota não salva:** ao sair do diário por um link do app com texto não salvo, numa nota nova ou em edição, a pessoa vê "Sua nota não foi salva" com "Salvar e sair", "Sair sem salvar" e "Continuar escrevendo". Ao recarregar ou fechar a aba, vale o aviso do próprio navegador.

**Critérios de aceite**
- CA-05.1: Nota salva aparece no diário ordenada por data decrescente; no mesmo dia, a mais recente vem primeiro.
- CA-05.2: Nota vinculada a tarefa aparece também no detalhe da tarefa, que abre no roadmap (RF-04).
- CA-05.3: Não é possível vincular nota a tarefa de outro usuário.
- CA-05.4: Progresso da fase = tarefas concluídas / tarefas não dispensadas.
- CA-05.5: Com texto não salvo, sair do diário pede confirmação; sem mudanças, sai direto.
- CA-05.6: "Salvar e sair" só sai depois de salvar; se falhar, a pessoa continua no diário com o texto na tela.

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

  Cenário: Sair com nota não salva
    Dado que escrevi uma nota e ainda não salvei
    Quando clico em "Roadmap" no menu
    Então vejo "Sua nota não foi salva"
    Quando escolho "Continuar escrevendo"
    Então continuo no diário com o texto na tela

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
- Análise disparada manualmente ("Analisar progresso"). A análise automática, 1x por dia quando há notas novas, fica para quando houver configurações para ligá-la (RF-11/RF-18).
- Usa notas dos últimos 14 dias (período fixo por enquanto) + tarefas/skills da fase atual.
- Sinais de bloqueio: menções repetidas de dificuldade na mesma tarefa/skill; tarefa `in_progress` sem avanço há ≥ 7 dias; notas com dúvidas não resolvidas.
- Saída estruturada: lista de bloqueios com `task_id`/`skill_id`, severidade (`low`|`medium`|`high`), evidências (trechos/IDs de notas) e sugestões.
- Sem notas suficientes (< 3 notas no período) → informar que faltam dados, sem chamar o LLM.
- Bloqueio resolvido quando a tarefa é concluída ou o usuário marca "resolvido".

**Página de bloqueios**
- **Resumo:** total de abertos, total de resolvidos e o período analisado, com a quantidade de notas do período e de tarefas da fase atual.
- **Lista:** paginada, com os filtros "Abertos" (padrão) e "Resolvidos". Os abertos vêm da maior para a menor severidade e, no empate, do mais recente para o mais antigo. Os resolvidos vêm do mais recente para o mais antigo.
- **Cada bloqueio mostra:** severidade em texto (alta, média ou baixa), a tarefa ou skill de origem, resumo, evidências (data e trecho da nota) e próximos passos sugeridos.
- **Ações em um bloqueio aberto:** "Marcar como resolvido", "Escrever nota", que leva ao diário, e, em cada próximo passo sugerido, "Adicionar às tarefas" (RF-04).
- **Durante a análise:** "Analisar progresso" fica desativado, a página mostra que a análise está em andamento e a lista atual continua visível.
- **Se a análise falhar:** a lista atual não muda, e a pessoa vê o erro com "Tentar novamente".
- **Nova análise:** existe no máximo um bloqueio aberto por tarefa ou skill. Se o sinal continua, o bloqueio aberto é atualizado. Se já foi resolvido, um sinal novo abre outro.
- **Quando não dá para analisar**, "Analisar progresso" fica desativado e a página explica o motivo:

| Situação | O que aparece | Ação |
|---|---|---|
| Menos de 3 notas no período | Progresso "N de 3 notas" | Escrever nota |
| Sem roadmap ativo | "Aceite a primeira fase do seu roadmap para analisar" | Ir para o roadmap |
| Sem chave de IA válida | "Configure sua chave de IA para continuar" | Configurar chave |

Se houver mais de uma situação, vale a primeira da tabela. Bloqueios já existentes continuam na lista.

**Critérios de aceite**
- CA-06.1: Análise retorna bloqueios referenciando apenas tarefas/skills/notas do próprio usuário.
- CA-06.2: Cada bloqueio mostra evidências rastreáveis às notas.
- CA-06.3: Poucas notas → mensagem informativa, sem custo de LLM.
- CA-06.4: Saída inválida do LLM é tratada conforme RNF-13/RNF-14.
- CA-06.5: A lista abre em "Abertos", ordenada por severidade e depois por data, e é paginada.
- CA-06.6: Marcar como resolvido tira o bloqueio de "Abertos", coloca em "Resolvidos" e atualiza os totais.
- CA-06.7: Analisar de novo não cria um segundo bloqueio aberto para a mesma tarefa ou skill.
- CA-06.8: Falha na análise mantém os bloqueios que já existiam.
- CA-06.9: Com menos de 3 notas, sem roadmap ativo ou sem chave válida, o botão fica desativado e a página mostra o motivo e a ação.
- CA-06.10: A severidade é sempre escrita em texto, nunca indicada só pela cor.
- CA-06.11: Adicionar uma sugestão às tarefas não resolve o bloqueio nem chama o LLM.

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

  Cenário: Bloqueios ordenados por severidade
    Dado que tenho um bloqueio aberto de severidade média e outro de severidade alta
    Quando abro a página de bloqueios
    Então vejo o de severidade alta primeiro

  Cenário: Analisar de novo sem duplicar
    Dado que existe um bloqueio aberto em "Dar feedback difícil"
    E escrevi novas notas com a mesma dificuldade
    Quando solicito "Analisar progresso"
    Então continuo com um único bloqueio aberto em "Dar feedback difícil"
    E ele mostra as novas notas como evidência

  Cenário: Falha durante a análise
    Dado que tenho 2 bloqueios abertos
    E o provedor de IA não responde a tempo
    Quando solicito "Analisar progresso"
    Então vejo a opção "Tentar novamente"
    E continuo vendo os 2 bloqueios abertos

  Cenário: Sem roadmap ativo
    Dado que tenho 3 notas no período e nenhum roadmap ativo
    Quando abro a página de bloqueios
    Então "Analisar progresso" aparece desativado
    E vejo um link para o roadmap
~~~

---

## RF-07 — Checklist de skills por fase

**Descrição:** Cada fase tem um checklist de skills. A IA avalia notas, tarefas concluídas e evidências para marcar cada skill como **dominada** ou **faltante**; o usuário pode sobrescrever manualmente.

**Regras**
- Status da skill: `missing` (padrão) | `in_progress` | `mastered`.
- Origem do status: `ai` | `user` | `evidence`.
- Marcação manual do usuário tem precedência sobre avaliação automática posterior (a IA pode sugerir, mas não sobrescreve decisão do usuário).
- A avaliação por IA só sugere `mastered` quando há evidência (tarefas concluídas, notas ou validação de link).
- A IA também só sugere, sem mudar o status, quando a origem é `evidence`: o que foi comprovado não é rebaixado.
- A pessoa muda o status nas fases aceitas, em andamento ou concluídas de um roadmap não arquivado. "Desfazer" devolve o status, a origem e a sugestão que a skill tinha antes da última mudança dela.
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
- Configuração: fase de referência (opcional), tipo (`technical` | `behavioral` | `mixed`), nível (`intern` | `junior` | `mid` | `senior` | `lead`), número de perguntas (3 a 15, padrão 5).
- **Exige roadmap ativo**, porque as perguntas seguem o cargo-alvo dele. Sem roadmap ativo, a tela abre no estado vazio, sem o formulário, com um link para criar o roadmap ou, se houver rascunho, para revisá-lo.
- A IA adapta a próxima pergunta com base nas respostas anteriores.
- No nível `intern` (Estágio), as perguntas não exigem experiência profissional: exemplos da faculdade, de cursos e de projetos pessoais valem como resposta.
- Se o roadmap foi feito a partir de uma vaga, as perguntas também consideram os requisitos dela.
- Feedback por resposta: nota 1–5, pontos fortes, pontos a melhorar, resposta-modelo resumida.
- Feedback final: nota geral, recomendação (`strong_hire` | `hire` | `lean_hire` | `no_hire`), resumo, lacunas ligadas a skills do roadmap e plano de estudo sugerido.
- Sessão pode ser encerrada antes do fim; feedback final considera apenas perguntas respondidas.
- Cada item do plano de estudo pode ir para a fase atual com "Adicionar às tarefas" (RF-04).
- Sessões ficam salvas no histórico.

**Critérios de aceite**
- CA-09.1: A primeira pergunta é coerente com o cargo-alvo e o tipo escolhido.
- CA-09.2: Cada resposta recebe feedback individual.
- CA-09.3: Ao terminar, a sessão recebe feedback final estruturado.
- CA-09.4: Sessões de outro usuário não são acessíveis.
- CA-09.5: No nível `intern`, nenhuma pergunta pressupõe emprego anterior, e o feedback não desconta pontos por falta dele.
- CA-09.6: Em roadmap feito a partir de uma vaga, pelo menos uma pergunta trata de um requisito dela.
- CA-09.7: Sem roadmap ativo, não é possível iniciar entrevista, nem pela API, e nenhuma chamada ao provedor de IA é feita. O histórico continua disponível.
- CA-09.8: Um item do plano de estudo adicionado às tarefas aparece na fase atual como opcional.

~~~gherkin
# language: pt
Funcionalidade: RF-09 Entrevista simulada com feedback

  Contexto:
    Dado que tenho um roadmap ativo para "Tech Lead"
    E tenho uma chave de IA válida configurada

  Cenário: Iniciar entrevista
    Quando inicio uma entrevista do tipo "mista", nível "lead", com 5 perguntas
    Então recebo a primeira pergunta relacionada ao cargo "Tech Lead"

  Cenário: Sem roadmap ativo
    Dado que ainda não tenho roadmap
    Quando abro a tela de entrevistas
    Então vejo "Crie o roadmap primeiro"
    E não vejo o formulário de nova entrevista

  Cenário: Entrevista de estágio
    Dado que tenho um roadmap ativo para "Estágio em desenvolvimento web"
    Quando inicio uma entrevista do tipo "comportamental", nível "estágio"
    Então a pergunta aceita um exemplo da faculdade, de um curso ou de um projeto pessoal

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
- **Primeiros passos**, derivados dos dados, sem estado salvo: (1) roadmap criado (RF-03), (2) chave de IA válida configurada (RF-02), (3) primeira nota escrita (RF-05), (4) primeira entrevista concluída (RF-09). Os passos 3 e 4 ficam bloqueados enquanto não houver roadmap. A tela mostra "N de 4". Sem roadmap, a ação principal é "Criar o roadmap", mesmo sem chave, porque a conversa a pede no fim.
- **Sem roadmap:** mostra os primeiros passos, uma prévia de exemplo da estrutura do roadmap (identificada como exemplo) e o que abre depois dele.
- **Com roadmap ativo:** fase atual com progresso; cartões de bloqueios abertos, skills da fase e última entrevista; até 3 notas recentes; **Esta semana** (até 5 tarefas da fase em andamento, as em andamento primeiro, depois as a fazer, por ordem); **Constância** (quais dos últimos 7 dias têm nota); **Foco sugerido** (o bloqueio aberto de maior severidade, com link para ele).
- **Com roadmap em rascunho** (nenhuma fase aceita): em vez da fase atual, mostra o rascunho com link para revisar as fases.
- Constância e foco são só da própria pessoa: não há ranking nem compartilhamento. Gamificação pública continua fora de escopo ([01 §5](./01-VISION-AND-SCOPE.md#5-fora-de-escopo-do-mvp-v2--backlog)).
- **Cabeçalho:** data de hoje, saudação e, com roadmap ativo, uma linha com cargo atual, cargo-alvo e "fase N de M". A saudação usa o nome da pessoa quando a conta tiver um; sem nome, mostra só a saudação.
- **Primeiros passos** ficam visíveis até a primeira fase ser aceita. Com roadmap em rascunho, aparecem junto do link para revisar as fases. Voltam a aparecer se a pessoa excluir o roadmap (RF-19) e não restar ativo nem rascunho; os passos que já têm dado, como a chave e a primeira nota, continuam concluídos.
- **Ações com roadmap ativo:** "Abrir roadmap" (principal), "Escrever nota de hoje" e "Gerar novo roadmap" (secundárias).
- **Volta depois de uma pausa:** com roadmap ativo e 7 dias ou mais sem escrever nota nem concluir tarefa, a fase atual mostra "Você parou aqui", com a data da última atividade, a tarefa ligada à última nota e um trecho dela. Se a nota não tiver tarefa em aberto, ou se não houver nota, mostra a primeira tarefa em aberto da fase.
- **Prazo vencido:** quando o prazo da fase atual passa (RF-04), o painel mostra "O prazo da fase N passou em dd/mm", quantas tarefas faltam, "Ajustar as datas" e "Manter as datas". Manter tira o aviso daquela fase até o prazo mudar.
- **Prazo sugerido:** o ajuste já vem com as semanas que as tarefas em aberto pedem no ritmo da pessoa, que é o número de tarefas concluídas na fase por semana, do começo dela até a última atividade. O valor é arredondado para cima, entre 1 e 52. Sem tarefa concluída, a sugestão é a duração estimada da fase.
- **No celular:** "Esta semana" vira a tarefa de agora e as duas próximas, em "Depois". Das notas recentes, aparece só a última.
- O texto da volta não cobra nem fala em atraso da pessoa.
- **Cartões:** cada um leva à sua tela. Sem dados, o cartão continua visível e diz isso: "Nenhum bloqueio aberto", "Nenhuma skill dominada ainda", "Nenhuma entrevista feita".
- **Falha ao carregar:** mostra uma mensagem de erro com "Tentar novamente"; o menu continua utilizável.
- **Estados vazios:** toda tela interna que lista ou resume dados tem um estado vazio com título, explicação de uma ou duas frases e uma ação principal ([11 §8](./11-VISUAL-IDENTITY.md#8-estados-vazios)).

**Critérios de aceite**
- CA-12.1: Conta sem roadmap vê os 4 passos com "N de 4"; os passos 3 e 4 aparecem bloqueados.
- CA-12.2: Um passo passa a concluído quando o dado correspondente passa a existir, sem ação manual.
- CA-12.3: Com roadmap ativo, o painel mostra a fase atual, o progresso e as tarefas da semana.
- CA-12.4: A constância mostra os dias com nota nos últimos 7 dias, só do próprio usuário.
- CA-12.5: O foco sugerido mostra o bloqueio aberto mais grave; sem bloqueios abertos, não aparece.
- CA-12.6: Abrir o painel não faz chamada ao provedor de IA.
- CA-12.7: Nenhum dado de outro usuário aparece no painel (RNF-09).
- CA-12.8: Os primeiros passos deixam de aparecer quando a primeira fase é aceita.
- CA-12.9: Conta sem nome vê a saudação sem nome, nunca o e-mail no lugar dele.
- CA-12.10: Cartão sem dados mostra o texto de ausência e continua levando à sua tela.
- CA-12.11: Sem chave e sem roadmap, a ação principal dos primeiros passos é criar o roadmap.
- CA-12.12: Depois de 7 dias sem atividade, o painel mostra onde a pessoa parou; com atividade mais recente, não mostra.
- CA-12.13: Com o prazo vencido, a pessoa ajusta ou mantém as datas no próprio painel, sem chamada ao LLM; depois de manter, o aviso não volta até o prazo mudar.

~~~gherkin
# language: pt
Funcionalidade: RF-12 Painel e primeiros passos

  Cenário: Conta nova sem roadmap
    Dado que estou autenticada, sem chave de IA e sem roadmap
    Quando abro o painel
    Então vejo "0 de 4" nos primeiros passos
    E o passo "Criar o seu roadmap" é a ação principal
    E os passos "primeira nota" e "entrevista simulada" aparecem bloqueados

  Cenário: Passo concluído automaticamente
    Dado que estou no painel com a chave de IA configurada e sem roadmap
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

  Cenário: Primeiros passos somem ao aceitar a primeira fase
    Dado que tenho um roadmap em rascunho e vejo os primeiros passos no painel
    Quando aceito a primeira fase
    E volto ao painel
    Então vejo a fase atual com seu progresso
    E não vejo mais os primeiros passos

  Cenário: Volta depois de uma pausa
    Dado que a minha última atividade foi há 28 dias
    E o prazo da fase 2 passou, com 5 tarefas em aberto
    E eu concluía 1 tarefa por semana
    Quando abro o painel
    Então vejo "Você parou aqui" com a data e a tarefa
    E vejo que o prazo da fase 2 passou
    Quando escolho "Ajustar as datas"
    Então a sugestão é de 5 semanas

  Cenário: Roadmap ativo sem bloqueios nem entrevistas
    Dado que tenho um roadmap ativo, nenhum bloqueio aberto e nenhuma entrevista feita
    Quando abro o painel
    Então o cartão de bloqueios mostra "Nenhum bloqueio aberto"
    E o cartão de entrevista mostra "Nenhuma entrevista feita"
    E "Foco sugerido" não aparece
~~~

---

## RF-13 — Navegação e menu lateral

**Descrição:** Menu presente em todas as telas da área logada. Leva a cada parte do app e mostra onde a pessoa está. Visual em [11 §7.1](./11-VISUAL-IDENTITY.md#71-estrutura).

**Itens**
| Grupo | Item | Leva a | Requisito |
|---|---|---|---|
| Topo | Notificações | Painel de notificações | RF-17 |
| Principal | Painel | Painel | RF-12 |
| Principal | Roadmap | Roadmap e fases | RF-03, RF-04 |
| Principal | Diário | Notas diárias | RF-05 |
| Principal | Bloqueios | Página de bloqueios | RF-06 |
| Principal | Skills | Skills e evidências | RF-07, RF-08 |
| Principal | Entrevistas | Entrevista simulada | RF-09 |
| Principal | Portfólio | Resumos de portfólio | RF-10 |
| Conta | Configurações | Perfil, Chave de IA e Conta e dados | RF-18, RF-02, RF-11, RF-17 |
| Conta | Sair | Encerra a sessão e volta ao login | RF-01 |

**Regras**
- A ordem é a da tabela, com o grupo Conta no pé do menu. "Notificações" vem antes do Painel, separado dos outros. O logo no topo leva ao painel, e o e-mail da conta aparece no fim.
- O item da tela atual fica destacado, também nas telas internas dele. Exemplo: gerar um roadmap destaca "Roadmap".
- **Configurações** reúne três seções, trocadas por abas no topo da tela: Perfil (dados que alimentam o próximo roadmap), Chave de IA (configuração da chave) e Conta e dados (e-mail, avisos, exportação e exclusão). O item do menu abre no Perfil. Cada seção tem o próprio endereço, então um link leva direto a ela.
- "Bloqueios" mostra a quantidade de bloqueios abertos; com zero, não mostra número. O valor vem do total da listagem paginada de bloqueios, sem endpoint novo e sem chamar a IA.
- Nenhum item fica bloqueado por falta de roadmap ou de chave: a tela abre no seu estado vazio ([11 §8](./11-VISUAL-IDENTITY.md#8-estados-vazios)).
- Um item só aparece no menu quando a tela dele existe no app.
- O menu não aparece nas telas públicas (login, cadastro, recuperação de senha e política de privacidade).
- Todos os itens funcionam pelo teclado, e um link "Pular para o conteúdo" vem antes do menu (RNF-17).
- Se a contagem de bloqueios falhar, o menu aparece sem o número.
- **No celular (abaixo de 960 px):** o menu vira uma barra inferior com Painel, Roadmap, Diário, Skills e "Mais". "Mais" abre Bloqueios, Entrevistas, Portfólio, Configurações e Sair. "Notificações" vira um sino no topo da tela, com a quantidade de não lidas.
- Na barra, a quantidade de bloqueios abertos aparece em "Mais". Nas telas que ficam dentro de "Mais", é ele que aparece destacado.
- A barra inferior some na conversa de geração do roadmap e enquanto há uma pergunta de entrevista aberta, para dar espaço ao teclado e à resposta. Essas telas têm um botão para voltar.

**Critérios de aceite**
- CA-13.1: Toda tela da área logada mostra o menu, menos as duas exceções da barra inferior no celular; as telas públicas não mostram.
- CA-13.2: Só o item da tela atual fica destacado, e leitores de tela o anunciam como página atual (`aria-current="page"`).
- CA-13.3: O número ao lado de "Bloqueios" é igual ao total de bloqueios abertos da própria pessoa e some quando o total é zero.
- CA-13.4: O número é atualizado depois de uma análise ou de marcar um bloqueio como resolvido, sem recarregar a página.
- CA-13.5: Conta sem roadmap consegue abrir todos os itens do menu.
- CA-13.6: "Sair" encerra a sessão conforme o RF-01.
- CA-13.7: Falha na contagem não impede o uso do menu.
- CA-13.8: Abaixo de 960 px, a barra inferior substitui o menu lateral, e todos os itens continuam acessíveis por ela, por "Mais" ou, no caso de "Notificações", pelo sino do topo.
- CA-13.9: Em qualquer seção de Configurações, o item "Configurações" fica destacado no menu, e a aba da seção aberta é anunciada como atual.

~~~gherkin
# language: pt
Funcionalidade: RF-13 Navegação e menu lateral

  Contexto:
    Dado que estou autenticada

  Cenário: Ver em que tela estou
    Quando abro o diário pelo menu
    Então o item "Diário" aparece destacado
    E nenhum outro item aparece destacado

  Cenário: Contagem de bloqueios
    Dado que tenho 2 bloqueios abertos
    Quando abro qualquer tela da área logada
    Então vejo "2" ao lado de "Bloqueios"
    Quando marco os 2 bloqueios como resolvidos
    Então não vejo número ao lado de "Bloqueios"

  Cenário: Conta nova navega pelo menu
    Dado que ainda não tenho roadmap
    Quando clico em "Skills"
    Então vejo o estado vazio da tela de skills

  Cenário: Navegar no celular
    Dado que uso uma tela de menos de 960 px e tenho 2 bloqueios abertos
    Quando abro o painel
    Então vejo a barra inferior com "Painel", "Roadmap", "Diário", "Skills" e "Mais"
    E vejo "2" em "Mais"
    Quando abro "Mais" e escolho "Bloqueios"
    Então vejo a página de bloqueios
    E "Mais" aparece destacado

  Cenário: Sair pelo menu
    Quando clico em "Sair"
    Então volto para a tela de login
~~~

---

## RF-14 — Login com Google e GitHub

**Descrição:** A pessoa cria a conta e entra com o Google ou o GitHub, sem criar senha. Telas em [11 §6](./11-VISUAL-IDENTITY.md#6-layout-das-telas-públicas-login-e-cadastro).

**Regras**
- Os botões "Continuar com o Google" e "Continuar com o GitHub" aparecem no login e no cadastro.
- O app usa só o identificador da conta no provedor, o nome e o e-mail **verificado** por ele. Sem e-mail verificado, o acesso é recusado com orientação.
- No primeiro acesso, a conta só é criada depois do aceite da Política de Privacidade (RNF-11) e da confirmação de 18 anos ou mais, com as datas guardadas, como no RF-01.
- Se o e-mail já tem conta, o provedor **não é ligado sozinho**: a pessoa digita a senha da conta uma vez para ligar. As tentativas contam para o bloqueio do RF-01.
- Nos acessos seguintes, a conta é achada pelo identificador do provedor, não pelo e-mail, que pode mudar lá.
- Conta criada por provedor nasce sem senha e com o e-mail confirmado. Ela pode criar uma senha depois pela recuperação (RF-15).
- O código de acesso do provedor serve só para o login: não é guardado, não é logado e não dá acesso a repositórios.
- A sessão é a mesma do RF-01.

**Critérios de aceite**
- CA-14.1: O primeiro acesso sem aceite da política ou sem a confirmação de 18 anos ou mais não cria conta.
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
    E confirmo que tenho 18 anos ou mais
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
- São uma abertura e 8 passos, nesta ordem: Roadmap, Diário, Bloqueios, Skills, Entrevistas, Portfólio, Configurações (onde fica a chave de IA) e "Comece por aqui", que leva a criar o roadmap.
- **Tour da tela:** os estados vazios de Roadmap, Diário, Bloqueios, Skills, Entrevistas e Portfólio têm o botão "Como funciona", com 2 ou 3 passos sobre aquela tela. Ele nunca abre sozinho.
- Todo passo permite avançar, voltar (menos no primeiro) e pular. As setas do teclado avançam e voltam, e Esc fecha.
- O tour só explica: não cria dados e não chama o provedor de IA.

**Critérios de aceite**
- CA-16.1: No primeiro acesso, o painel abre com o tour; depois de concluir, pular ou fechar, ele não abre mais sozinho, nem em outro aparelho.
- CA-16.2: "Fazer o tour" e "Como funciona" abrem o tour a qualquer momento, mesmo depois de visto.
- CA-16.3: O último passo do tour geral leva à conversa que cria o roadmap (RF-03).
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
| Login feito | RF-01 | Sim | Não | Não | Você entrou na sua conta |
| Conta criada | RF-01 | Sim | Não | Não | Conta criada |
| Logout feito | RF-01 | Sim | Não | Não | Você saiu da sua conta |
| Roadmap criado | RF-03 | Sim | Não | Não | Roadmap criado, com "Ver roadmap" |
| Nota salva ou editada | RF-05 | Sim | Não | Não | Nota salva |
| Nota excluída | RF-05 | Sim | Não | Não | Nota excluída, com "Desfazer" |
| Status de skill mudado pela pessoa | RF-07 | Sim | Não | Não | Status salvo, com "Desfazer" |
| Fase editada | RF-04 | Sim | Não | Não | Fase atualizada |
| Tarefa dispensada | RF-04 | Sim | Não | Não | Tarefa dispensada, com "Desfazer" |
| Datas da fase ajustadas | RF-04 | Sim | Não | Não | Datas ajustadas, com "Desfazer" |
| Sugestão adicionada às tarefas | RF-06, RF-09 | Sim | Não | Não | Tarefa adicionada |
| Texto do portfólio copiado ou salvo | RF-10 | Sim | Não | Não | Texto copiado / Texto salvo |
| Chave salva ou removida | RF-02 | Sim | Não | Não | Chave validada e salva / Chave salva sem verificação / Chave removida |
| Roadmap excluído | RF-19 | Sim | Não | Não | Roadmap excluído |
| Perfil salvo | RF-18 | Sim | Não | Não | Perfil salvo |
| Dados exportados | RF-11 | Sim | Não | Não | Preparando o arquivo…, depois Arquivo pronto |
| Falha ao salvar ou sem conexão | Todos | Sim | Não | Não | A nota não foi salva, com "Tentar de novo" |
| Roadmap pronto com a pessoa em outra tela | RF-03 | Sim, o mesmo "Roadmap criado" | Sim | Opcional | O seu rascunho está pronto |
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
- Sair da conta fecha os toasts abertos.
- Erro de campo aparece ao lado do campo, nunca em toast. Falha ao salvar nunca apaga o que a pessoa escreveu.

**Regras das notificações**
- O item "Notificações" do menu mostra quantas não foram lidas e abre um painel com as mais recentes. "Ver todas" leva à página com a lista completa, paginada, da mais nova para a mais antiga, com o filtro "Não lidas".
- Abrir uma notificação leva à tela do assunto e a marca como lida. "Marcar todas como lidas" pode ser desfeito.
- Se a pessoa já está vendo o resultado na tela, a notificação nasce lida.
- O mesmo acontecimento não repete aviso: um por bloqueio, por link e por fase em cada evento. Para a chave, um aviso por problema, até ela voltar a funcionar ou ser trocada.
- **Prazo da fase:** é o do RF-04, já com os ajustes da pessoa. O aviso sai quando resta um quarto do prazo, arredondado para cima em semanas. Fase sem prazo não gera aviso, e ajustar as datas não repete o aviso que já saiu.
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

---

## RF-18 — Perfil

**Descrição:** A pessoa diz quem é hoje, e o app usa isso para começar o próximo roadmap e para saudá-la pelo nome. Telas em [11 §7.6](./11-VISUAL-IDENTITY.md#76-bloqueios-entrevistas-portfólio-conta-e-perfil).

**Campos**
| Campo | Regra |
|---|---|
| Nome | Até 120 caracteres |
| Idioma dos textos da IA | Português (Brasil), inglês ou espanhol; padrão português (Brasil) |
| Cargo hoje | Até 120 caracteres; aceita "Estudante" e "Busco o primeiro emprego" |
| Anos de experiência | Inteiro de 0 a 50 |
| Horas de estudo por semana | Inteiro de 1 a 60 |
| Stack | Até 20 itens, de até 120 caracteres cada, sem repetir (maiúsculas e minúsculas contam como iguais) |

**Regras**
- Só o idioma é obrigatório, e ele já vem preenchido. Os outros campos podem ficar vazios.
- Leitura e gravação em `GET /perfil` e `PUT /perfil`. O `PUT` grava todos os campos de uma vez e não chama o provedor de IA.
- **Próximo roadmap:** a conversa do RF-03 começa com os dados do perfil. O que a pessoa mudar na conversa vale para aquele roadmap.
- **Preenchimento automático:** quando um roadmap é criado, as respostas da conversa completam os campos do perfil que estão vazios. Campo preenchido nunca é trocado sozinho.
- Mudar o perfil não altera roadmaps que já existem: cada um guarda os próprios dados.
- O idioma vale para os textos que a IA gerar depois da mudança. A interface continua em português.
- **Privacidade:** cargo, anos, horas, stack e idioma vão para o provedor da chave da pessoa só quando a IA é chamada. O nome nunca vai.
- Conta criada pelo Google ou GitHub (RF-14) começa com o nome que veio de lá.
- Sem foto no MVP: o app mostra as iniciais do nome ou, sem nome, um ícone de pessoa.
- E-mail, avisos, exportação e exclusão ficam em Conta e dados (RF-11, RF-17), a aba ao lado em Configurações (RF-13).

**Critérios de aceite**
- CA-18.1: Salvar com dados válidos mostra o toast "Perfil salvo", e os dados continuam lá ao reabrir a tela.
- CA-18.2: Anos fora de 0 a 50 ou horas fora de 1 a 60 mostram o erro ao lado do campo, nada é salvo e o que foi digitado continua na tela.
- CA-18.3: Item repetido na stack ou acima de 20 não entra na lista, e a tela diz por quê.
- CA-18.4: Com o perfil preenchido, a conversa de um novo roadmap já traz cargo, anos, horas e stack, todos editáveis.
- CA-18.5: Mudar o perfil não altera nenhum roadmap existente.
- CA-18.6: Criar um roadmap completa só os campos vazios do perfil.
- CA-18.7: O nome não aparece em nenhuma chamada ao provedor de IA.
- CA-18.8: Uma pessoa só lê e grava o próprio perfil (RNF-09).

~~~gherkin
# language: pt
Funcionalidade: RF-18 Perfil

  Contexto:
    Dado que estou autenticada

  Cenário: Salvar o perfil
    Quando informo o nome "Ana Souza", o cargo "Dev Pleno" e 6 horas por semana
    E salvo o perfil
    Então vejo "Perfil salvo"
    E o painel me saúda pelo nome "Ana Souza"

  Cenário: Valor fora do limite
    Quando informo 70 horas por semana
    E salvo o perfil
    Então vejo "Informe de 1 a 60 horas." ao lado do campo
    E nada é salvo

  Cenário: Próximo roadmap parte do perfil
    Dado que o meu perfil tem o cargo "Dev Pleno" e a stack "Java"
    Quando abro a geração de roadmap
    Então a resposta do cargo atual já vem com "Dev Pleno"
    E os detalhes já vêm com a stack "Java"
    E posso mudar os dois antes de gerar

  Cenário: Perfil vazio é completado pela conversa
    Dado que o meu perfil tem o nome "Ana Souza" e mais nada
    Quando crio um roadmap com o cargo atual "Dev Júnior" e 5 horas por semana
    Então o meu perfil passa a ter o cargo "Dev Júnior" e 5 horas por semana
    E o nome continua "Ana Souza"
~~~

---

## RF-19 — Exclusão de roadmap

**Descrição:** A pessoa apaga um roadmap que não quer mais, como um teste ou um cargo escolhido por engano, sem excluir a conta. As notas do diário ficam, porque foi ela que escreveu. Telas em [11 §7.3](./11-VISUAL-IDENTITY.md#73-roadmap-em-trilha).

**Regras**
- Vale para roadmap em qualquer status: `draft`, `active`, `completed` ou `archived`. Não precisa de chave de IA e não chama a IA.
- **Onde fica:** um botão de lixeira, com o nome "Excluir roadmap", no canto do topo do roadmap aberto. Ele abre a confirmação.
- **O que é apagado:** o roadmap com as fases, tarefas, skills, links de evidência, bloqueios, entrevistas e textos do portfólio, e as notificações sobre qualquer um deles.
- **O que fica:** as notas do diário, sem a ligação com o roadmap, as tarefas e as skills; o perfil; a chave de IA; o registro de uso da IA.
- Tudo é apagado de uma vez: se algo falhar, nada é apagado. Não dá para desfazer.
- Nenhum outro roadmap é ativado ou desarquivado por causa da exclusão.

**Confirmação**
- Uma janela mostra o título do roadmap, avisa que não dá para desfazer e lista o que será apagado e o que fica, com as quantidades: fases, tarefas e quantas já foram concluídas, links, bloqueios, entrevistas, textos do portfólio e notas.
- As quantidades vêm do servidor quando a janela abre. O que tem zero não aparece. Se a contagem falhar, a lista aparece sem números, e ainda dá para excluir.
- O foco começa em "Cancelar". Cancelar, Esc e clicar fora fecham a janela sem apagar nada, e o foco volta para a lixeira.
- Durante a exclusão, o botão mostra "Excluindo…" e a janela não aceita outro clique nem fecha.
- Se falhar, a janela continua aberta com "O roadmap não foi excluído" e "Tentar de novo".

**Depois de excluir**
- A pessoa vai para o painel e vê o toast "Roadmap excluído", sem "Desfazer". Se havia notas ligadas, o toast diz quantas continuam no diário.
- O painel segue o RF-12: mostra o roadmap ativo ou o rascunho que restar. Sem nenhum dos dois, volta aos primeiros passos, com "Criar o roadmap" como ação principal.
- Abrir o endereço de um roadmap excluído mostra a mesma tela de não encontrado de um endereço que nunca existiu.

**API**
- `DELETE /roadmaps/{id}` responde `204`. Repetir responde `204` de novo.
- Roadmap de outra pessoa ou que não existe também responde `204`, sem apagar nada, para não revelar que existe (RNF-09).
- Se a IA estiver gerando outra versão de uma fase (RF-04), a exclusão não espera, e o resultado é descartado.
- Repetir a criação com a `Idempotency-Key` de um roadmap já excluído não chama a IA nem recria o roadmap: responde `404`.
- As telas criadas por fatias posteriores (diário, bloqueios, entrevistas, portfólio) acrescentam a própria linha à contagem da janela.

**Critérios de aceite**
- CA-19.1: Excluir apaga o roadmap e tudo o que a regra lista, e nenhum desses dados volta a aparecer no app nem na exportação (RF-11).
- CA-19.2: As notas continuam no diário com o mesmo texto e a mesma data, sem tarefa, skill nem roadmap ligados.
- CA-19.3: Nada é apagado antes de a pessoa confirmar na janela.
- CA-19.4: A janela mostra as quantidades atuais do roadmap e não mostra linha com zero.
- CA-19.5: Falha no meio da exclusão deixa o roadmap inteiro como estava, e a janela oferece tentar de novo.
- CA-19.6: Tentar excluir o roadmap de outra pessoa não apaga nada e recebe a mesma resposta de um roadmap que não existe (RNF-09).
- CA-19.7: Excluir um roadmap não muda os outros roadmaps da pessoa.
- CA-19.8: Excluir não chama o provedor de IA e funciona sem chave.
- CA-19.9: A lixeira e a janela funcionam só com o teclado, e o foco volta para a lixeira ao cancelar (RNF-17).

~~~gherkin
# language: pt
Funcionalidade: RF-19 Exclusão de roadmap

  Contexto:
    Dado que estou autenticada

  Cenário: Excluir o roadmap ativo e manter as notas
    Dado que tenho um roadmap ativo com 5 fases e 41 tarefas, 20 já concluídas
    E 11 notas ligadas às tarefas dele
    Quando escolho "Excluir roadmap" no topo do roadmap
    Então vejo "5 fases e 41 tarefas, 20 já concluídas" no que será apagado
    E vejo que as minhas 11 notas ficam
    Quando confirmo a exclusão
    Então vou para o painel e vejo "Roadmap excluído"
    E a ação principal é "Criar o roadmap"
    E as 11 notas continuam no diário, sem tarefa ligada

  Cenário: Excluir um rascunho sem perder o roadmap ativo
    Dado que tenho um roadmap ativo e outro em rascunho
    Quando excluo o rascunho
    Então o rascunho deixa de existir
    E o painel mostra o roadmap ativo, sem mudanças

  Cenário: Desistir da exclusão
    Dado que abri a janela de exclusão
    Quando aperto Esc
    Então a janela fecha e nada é apagado
    E o foco volta para a lixeira

  Cenário: Falha ao excluir
    Dado que abri a janela de exclusão
    Quando confirmo e o servidor falha
    Então vejo "O roadmap não foi excluído" com "Tentar de novo"
    E o roadmap continua com todas as fases e tarefas

  Cenário: Roadmap de outra pessoa
    Dado que existe um roadmap de outra pessoa
    Quando envio a exclusão com o id dele
    Então recebo a mesma resposta de um roadmap que não existe
    E o roadmap da outra pessoa continua igual

  Cenário: Repetir a exclusão
    Dado que excluí um roadmap
    Quando envio a mesma exclusão outra vez
    Então recebo a mesma resposta
    E nenhum outro dado é apagado
~~~
