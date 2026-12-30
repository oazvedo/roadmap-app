# 11 — Identidade Visual

> Decisão registrada em [ADR-0012](./adr/0012-identidade-visual-rampa.md), que substitui a [ADR-0009](./adr/0009-identidade-visual-sinal.md). Vale para todas as telas do app.
> Referência visual: página "Rampa" do [canvas do design system](https://claude.ai/artifact/Pisy4qUHsGppFyGQzjuGeB).
> Este documento diz **o que** a interface deve ser, não como o código faz. A troca do tema no frontend segue o [plano da identidade Rampa](./plans/identidade-rampa.md).

## 1. Conceito

Um app de estudo e carreira para estudantes e devs: adulto, direto e com personalidade própria. A carreira é uma **linha que sobe em degraus curvos**: contínua no que a pessoa aceitou, pontilhada no que a IA propõe, com um marcador branco em hoje. Essa linha é a assinatura; o resto da tela fica quieto.

## 2. Paleta Azul-tinta e céu

Cada cor é um token com **função fixa**. Componentes usam a função, nunca o HEX, para que outra paleta possa entrar só trocando os valores.

| Função | Nome | HEX | Uso |
|---|---|---|---|
| Faixa | Noite | `#14213F` | Faixa principal da tela e painel do login; botão sobre o Céu |
| Ação | Azul-tinta | `#2450B2` | Botão principal, link, linha aceita, progresso, foco |
| Destaque | Céu | `#A6D0FF` | Ação sobre a Noite, tarefa de agora, dúvida que se repete |
| Trecho | Céu claro | `#E1EFFF` | Trecho destacado numa nota, opção selecionada |
| Fundo | Chão | `#EFF1F5` | Fundo das páginas e do menu |
| Superfície | Papel | `#FFFFFF` | Cartões, campos, item ativo do menu |
| Texto | Tinta | `#151A26` | Texto principal |
| Texto de apoio | Grafite | `#535B6E` | Descrições, datas, dicas |
| Contorno | Contorno | `#7A8295` | Borda de campo e pontilhado sobre fundo claro |
| Divisória | Linha | `#DCE0E8` | Divisórias dentro de cartões (decorativa) |
| Alerta | Alerta | `#B3261E` | Erro, contagem de bloqueios, rejeitar e excluir |

Cores de apoio:

| Token | HEX | Uso |
|---|---|---|
| Ação, mouse em cima | `#1B3F90` | Botão principal |
| Destaque, mouse em cima | `#BFDDFF` | Botão sobre a Noite |
| Azul-gelo | `#EEF5FF` | No celular: tópico atual, balão e aviso |
| Apoio no celular | `#41506F` | Descrições e datas sobre branco e azul claro |
| Contorno no celular | `#7089BB` | Borda de campo, borda tracejada e pontilhado |
| Botão secundário | `#E2E6EE` (mouse em cima: `#D3D9E5`) | Botão secundário, trilho do seletor |
| Texto na faixa | `#C0CAE0` | Texto de apoio sobre a Noite |
| Pontilhado na faixa | `#7E8FB8` | Fases propostas sobre a Noite |
| Trilha de progresso | `#CBD2E0` | Tarefas e skills por fazer |

No celular, o branco predomina e o azul fica nos detalhes. As trocas estão no [§7.8](#78-visual-no-celular).

Regras:
- No máximo **um** botão principal por área da tela.
- Vermelho só para erro, bloqueio e ação destrutiva. Sucesso usa o Azul-tinta com texto, sem verde.
- Nada de gradiente nem sombra em cartão. A cor nunca é o único sinal: traço, ícone ou texto acompanham.
- **Só tema claro no MVP.** A escolha de paleta pelo usuário é uma ideia em aberto, sem requisito.

### 2.1 Contraste (WCAG 2.1 AA, RNF-17)

| Par | Contraste | Mínimo |
|---|---|---|
| `#151A26` sobre `#FFFFFF` / `#EFF1F5` | 17,4:1 / 15,4:1 | 4,5:1 |
| `#535B6E` sobre `#FFFFFF` / `#EFF1F5` | 6,8:1 / 6,0:1 | 4,5:1 |
| `#2450B2` sobre `#FFFFFF` / `#EFF1F5` / `#E1EFFF` | 7,3:1 / 6,5:1 / 6,3:1 | 4,5:1 |
| `#FFFFFF` sobre `#2450B2` / `#1B3F90` (botão) | 7,3:1 / 9,7:1 | 4,5:1 |
| `#151A26` sobre `#E2E6EE` / `#E1EFFF` | 13,9:1 / 14,9:1 | 4,5:1 |
| `#FFFFFF` / `#C0CAE0` sobre `#14213F` | 15,9:1 / 9,7:1 | 4,5:1 |
| `#14213F` sobre `#A6D0FF` / `#BFDDFF` | 9,9:1 / 11,4:1 | 4,5:1 |
| `#B3261E` sobre `#FFFFFF` / `#EFF1F5` / `#E2E6EE` | 6,5:1 / 5,8:1 / 5,2:1 | 4,5:1 |
| `#7A8295` sobre `#FFFFFF` / `#EFF1F5` (contorno) | 3,8:1 / 3,4:1 | 3:1 |
| `#7E8FB8` sobre `#14213F` (pontilhado) | 4,9:1 | 3:1 |
| `#14213F` sobre `#FFFFFF` / `#EEF5FF` / `#E1EFFF` (celular) | 15,9:1 / 14,5:1 / 13,6:1 | 4,5:1 |
| `#41506F` sobre `#FFFFFF` / `#EEF5FF` / `#E1EFFF` (celular) | 8,1:1 / 7,4:1 / 6,9:1 | 4,5:1 |
| `#535B6E` sobre `#EEF5FF` / `#E1EFFF` (celular) | 6,2:1 / 5,8:1 | 4,5:1 |
| `#2450B2` sobre `#EEF5FF` (celular) | 6,7:1 | 4,5:1 |
| `#7089BB` sobre `#FFFFFF` / `#EEF5FF` / `#E1EFFF` (contorno no celular) | 3,5:1 / 3,2:1 / 3,0:1 | 3:1 |

Cor nova ou par novo só entra com o contraste medido nesta tabela.

## 3. Tipografia

| Papel | Fonte | Peso | Exemplo de uso |
|---|---|---|---|
| Títulos | Red Hat Display | 700–800, espaçamento −0,01 a −0,03 em | Título de página, fase, tarefa em destaque |
| Texto | Red Hat Text | 400–600 | Parágrafos, campos, botões, menu |
| Código | Red Hat Mono | 500 | **Só** código, atalhos de teclado e a chave mascarada |

| Estilo | Tamanho / altura de linha |
|---|---|
| Título do login | 54 / 57 px |
| Tarefa em destaque | 38 / 43 px |
| Título de página | 34 / 40 px |
| Título de fase | 23 / 30 px |
| Título de cartão | 21 / 28 px |
| Escrita (diário e resposta) | 20 / 33 px |
| Texto, rótulo e dica | 16 / 25 px |
| Código | 15 / 23 px |

Texto de interface em pt-BR, com acentos, em frases curtas e na segunda pessoa ("Informe seus dados").

## 4. Elementos de marca

- **Logo:** um degrau curvo em Azul-tinta com um ponto azul no alto (`#5A9DF0`), seguido de `Career Roadmap` em Red Hat Display. O nome do produto continua **Career Roadmap AI** em títulos de página e textos.
- **Linha contínua:** fase aceita. O cartão da fase fica branco.
- **Linha pontilhada:** fase proposta pela IA. O cartão fica sem fundo, com borda tracejada de 2 px, até a pessoa aceitar.
- **Marcador branco:** onde a pessoa está hoje. Só existe um por roadmap.
- **Céu claro no texto:** trecho de nota em que a mesma dúvida se repete.

## 5. Componentes

| Elemento | Especificação |
|---|---|
| Cantos | Faixa principal 34–38 px; cartões 26 px; campos 14–16 px; botões e menu em cápsula |
| Cartão | Fundo branco, sem borda e sem sombra |
| Botão principal | Altura 46 px, Azul-tinta, texto branco 16 px peso 600; sobre a Noite, Céu com texto Noite |
| Botão secundário | Altura 46 px, fundo `#E2E6EE`, texto Tinta |
| Botão de texto | Sem fundo, texto Azul-tinta; em ação destrutiva, Alerta |
| Botão destrutivo | Altura 46 px, fundo Alerta, texto branco; só na janela que confirma uma exclusão |
| Botão desativado | Fundo Chão, texto Grafite, com o motivo escrito ao lado ou abaixo |
| Campo | Altura 50 px, fundo branco, borda Contorno de 1,5 px, rótulo acima |
| Campo de data | Mesmo visual do Campo: a data se digita em dia/mês/ano, e o ícone à direita abre o calendário em português. Dia escolhido em círculo Azul-tinta com texto branco, hoje em Azul-tinta com um ponto, dias fora do limite apagados. Escolher um dia fecha o calendário; o rodapé traz "Hoje", quando o dia é permitido, e "Limpar", quando o campo é opcional |
| Campo com erro | Borda e mensagem em Alerta, com `role="alert"` e `aria-invalid` no campo |
| Seletor de opções | Trilho `#E2E6EE` em cápsula, opção ativa branca com texto Azul-tinta |
| Dropdown (celular) | Mesmo visual do Campo, com seta à direita; é o `<select>` nativo, com `<label>` sempre visível acima e dica opcional abaixo ([§7.7](#77-acessibilidade-no-celular-rnf-17)) |
| Link | Azul-tinta, peso 600 |
| Foco visível | Contorno de 3 px Azul-tinta afastado 2 px; sobre a Noite, Céu |

Os componentes continuam sendo os do Untitled UI ([08](./08-FRONTEND-ARCHITECTURE.md)); muda o tema, não a biblioteca.

## 6. Layout das telas públicas (login e cadastro)

Duas metades: a faixa Noite à esquerda, com logo, título e a linha subindo; o formulário à direita, sem cartão, sobre o Chão.

```text
┌───────────────────────────────┬──────────────────────┐
│ [logo] Career Roadmap         │                      │
│ Do cargo de hoje ao           │  Entrar              │
│ cargo que você quer           │  texto de apoio      │
│                      . · ˙    │  [ campos ]          │
│              . · ˙            │  [ botão principal ] │
│ ━━━━╯ (hoje)                  │  link p/ outra tela  │
└───────────────────────────────┴──────────────────────┘
```

- Formulário com até 360 px de largura, centrado na sua metade.
- Login e cadastro começam pelos botões do Google e do GitHub (RF-14): cápsulas brancas com borda Contorno e o ícone oficial de cada um. Depois vem "ou use o e-mail" e os campos.
- No login, a linha já tem um trecho contínuo; no cadastro, está toda pontilhada, com o marcador no início.
- Referência visual: página "Entrada e primeiro acesso" do [canvas](https://claude.ai/artifact/Pisy4qUHsGppFyGQzjuGeB).
- **Telas estreitas (abaixo de 960 px):** a faixa fica em cima, menor, e o formulário vem logo abaixo, na largura toda.

| Tela | Título da faixa | Título do formulário | Texto de apoio |
|---|---|---|---|
| Login | Do cargo de hoje ao cargo que você quer | Entrar | Roadmap em fases, diário e entrevistas simuladas, com a sua chave de IA. |
| Cadastro | Comece pelo cargo que você quer | Crie sua conta | Crie a conta, conecte a sua chave de IA e receba um roadmap em fases para o seu objetivo. |

### 6.1 Estados e mensagens (RF-01)

| Tela | Situação | O que aparece |
|---|---|---|
| Login | Campos vazios | "Informe o e-mail e a senha." |
| Login | E-mail ou senha errados | "E-mail ou senha incorretos." (mesma mensagem nos dois casos, para não revelar quais e-mails existem); a senha é limpa |
| Login | 5 falhas em 15 minutos | Aviso "Muitas tentativas sem sucesso. Por segurança, o login está bloqueado por 15 minutos." e botão desativado |
| Login | Enviando | Botão com indicador de carregando e desativado |
| Cadastro | E-mail inválido | "Informe um e-mail válido." |
| Cadastro | E-mail já cadastrado | "Este e-mail já está em uso." |
| Cadastro | Senha | Dica fixa "Mínimo de 10 caracteres", em Grafite; ao atingir 10 ganha um ✓ em Azul-tinta e, se enviar com menos, fica em Alerta |
| Cadastro | Política de Privacidade | Checkbox obrigatório "Li e aceito a Política de Privacidade…"; sem ele: "Para criar a conta, aceite a Política de Privacidade." |
| Cadastro | Idade | Checkbox obrigatório "Tenho 18 anos ou mais"; sem ele: "Para criar a conta, confirme que você tem 18 anos ou mais." |
| Cadastro | Conta criada | "Conta criada", com o aviso do link de confirmação, "Reenviar o link" e a ação "Ir para o painel", que abre o tour (RF-16) |
| Google ou GitHub | Primeiro acesso | "Falta só um passo", com nome e e-mail da conta, o aceite da política e a confirmação de 18 anos ou mais (RF-14) |
| Google ou GitHub | E-mail já tem conta | "Este e-mail já tem conta" e o campo de senha para ligar o provedor (RF-14) |
| Esqueci a senha | Link pedido | "Confira o seu e-mail": "Se ana@example.com tiver uma conta, o link chega em alguns minutos." (RF-15) |
| Nova senha | Senha salva | "Senha trocada" e o botão "Entrar" (RF-15) |
| Nova senha | Link vencido ou usado | "Este link não vale mais" e o botão "Pedir outro link" (RF-15) |

Campos: e-mail (`autocomplete="email"`) e senha (`current-password` no login, `new-password` no cadastro), com botão de mostrar/ocultar senha com `aria-label`.

## 7. Telas internas do app

> Referência visual: página "Rampa" do [canvas](https://claude.ai/artifact/Pisy4qUHsGppFyGQzjuGeB). O [protótipo anterior](https://claude.ai/artifact/RthDkfVTE9mUL8phNkBPuR) continua valendo para o conteúdo dos estados vazios.

### 7.1 Estrutura

- **Casca:** menu lateral de 236 px sobre o próprio Chão, sem borda, com ícone e nome; o item ativo é uma cápsula branca. Configurações e Sair ficam no pé do menu. Itens e comportamento no [RF-13](./02-FUNCTIONAL-SPECS.md#rf-13--navegação-e-menu-lateral).
- **Topo da tela:** faixa Noite quando a tela tem um estado para mostrar (Painel, Roadmap, Skills, entrevista em andamento, chave salva, Perfil); nas outras, só título e uma frase.
- **Duas colunas:** conteúdo principal (3 partes) e contexto (2 partes), com 20 px entre elas. Abaixo de 960 px a lateral desce e o menu vira uma barra inferior com Painel, Roadmap, Diário, Skills e "Mais" ([canvas](https://claude.ai/artifact/L6ANsHsoQDt13rK3AZyd1X)).

### 7.2 Progresso

- Tarefas de uma fase: **um ponto por tarefa**, cheio quando concluída e com miolo Céu na tarefa de agora, sempre com o texto "8 de 13 tarefas".
- Cada skill tem a sua barra de 8 px com a porcentagem à direita (CA-07.5), com `role="progressbar"`, `aria-valuenow`, `aria-valuemin`, `aria-valuemax` e `aria-label`. A fase mostra "4 de 9 dominadas (44%)".

### 7.3 Mapa do roadmap

A tela mostra uma fase por vez, em três partes: o mapa na faixa Noite, o tópico aberto e o resumo da fase. Regras em RF-04.

**Mapa.** As fases ficam no topo da faixa, em cápsulas; a escolhida é Céu. Cada tópico é um degrau da linha, com o nome e a contagem embaixo. A linha é contínua até a tarefa atual e pontilhada depois; em fase proposta, é toda pontilhada. Cada tarefa é um círculo de 52 px:

| Ponto | Aparência |
|---|---|
| Feita | Fundo Céu, ícone Noite |
| Atual | Fundo branco, ícone Ação |
| A fazer | Só contorno, ícone claro |
| Dispensada | Contorno pontilhado |
| Escolhida | Anel branco em volta, em qualquer estado |

O ícone diz o passo: livro para Entender, lápis para Praticar e balão para Mostrar. São os mesmos ícones das colunas, então o mapa dispensa legenda. O nome acessível do ponto traz o passo, o título e o estado, porque cor e ícone não bastam sozinhos.

**Tópico aberto.** Cartão com o nome, a frase e três colunas sobre Chão. O cartão é branco na fase aceita e pontilhado, sem fundo, na proposta. Marcar é um botão redondo à esquerda, e o título abre a descrição e as notas ali mesmo.

**Ações.** Aceitar, editar, pedir outra versão, rejeitar e concluir ficam num bloco Céu claro entre o mapa e o cartão. Só a fase atual tem o prazo, com "Ajustar datas" ao lado, no resumo. Depois de concluir, o foco vai para "Gerar o texto".

**Celular.** O mapa ocupa a tela, e a tarefa abre em tela própria. As colunas dão lugar aos ícones do caminho:

- **Topo:** o nome da fase abre uma folha com todas as fases e o estado de cada uma. Ao lado ficam o sino, a lixeira e as opções. Abaixo, "Fase 2 de 5", o progresso, o prazo e a legenda dos três passos.
- **Caminho:** sobe do primeiro tópico, embaixo, ao último, em cima, e troca de lado a cada tarefa. A linha é cheia e Azul-tinta no que foi feito e pontilhada no que vem. Abre com a tarefa atual no meio da tela.
- **Pontos:** 48 px. Feita: fundo Azul-tinta, ícone branco. A fazer: branco com borda tracejada. Dispensada: a palavra "Dispensada" abaixo do título, e a linha passa cheia por ela. Atual: 64 px, borda Azul-tinta e anel Céu, com o passo, o título e "Continuar" ao lado.
- **Tópicos:** o nome e a contagem ficam no lado livre do caminho. A frase aparece no tópico atual e nas fases propostas. O tópico atual tem fundo Azul-gelo.
- **Fim da fase:** no alto do caminho ficam a próxima fase, o objetivo e as skills. Em fase proposta, o objetivo e as skills ficam embaixo, onde a tela abre, e "Mais opções" e "Aceitar fase" ficam presos acima da barra.
- **Tarefa:** no topo, o caminho do tópico, para trocar de tarefa. Depois, o passo, o título, a descrição, o campo "Onde você travou?", as notas e "Dispensar tarefa". "Concluir", "Reabrir" ou, na dispensada, "Voltar para a lista" fica preso acima da barra. Em fase proposta, só leitura.
- **Ao concluir:** a tela volta ao caminho, e o trecho novo é desenhado em 900 ms. Com movimento reduzido, aparece pronto.

Referência: telas 5.2, 5.4 e 5.5 do [protótipo](https://claude.ai/artifact/RthDkfVTE9mUL8phNkBPuR) e 3.3 (Roadmap e Tarefa aberta), 3.7 e 3.8 do [canvas de celular](https://claude.ai/artifact/L6ANsHsoQDt13rK3AZyd1X).

**Excluir roadmap (RF-19):** no canto superior direito da faixa Noite, um ícone de lixeira vermelho, em `#FF6B60` e sem fundo, com área de toque de 46 px e o nome "Excluir roadmap". Esse tom é só para a faixa Noite, onde o Alerta não tem contraste suficiente (2,4:1, contra 5,7:1). Com o mouse em cima, ganha um fundo claro translúcido. No celular, que não tem a faixa, a lixeira fica no topo do Roadmap, em Alerta. A janela (`role="alertdialog"`) traz a pergunta, o título do roadmap, os blocos "O que será apagado" e "O que fica", o botão destrutivo e "Cancelar", que recebe o foco. Referência: telas 5.7 a 5.9 do [protótipo](https://claude.ai/artifact/RthDkfVTE9mUL8phNkBPuR) e 3.10 a 3.12 do [canvas de celular](https://claude.ai/artifact/L6ANsHsoQDt13rK3AZyd1X).

### 7.4 Conversa de roadmap (RF-03)

Cartão de conversa com balões: a IA em Chão, a pessoa em Azul-tinta com texto branco. O campo de resposta fica fixo na base do cartão. Durante a geração, o progresso aparece como uma mensagem da IA, com botão "Cancelar". Ao terminar, a IA resume o resultado e oferece "Ver o meu roadmap".

O progresso tem duas partes:

- **Percentual:** dentro de um círculo de 76 px, ao lado de "Montando o seu roadmap", com a borda de 7 px se enchendo de Azul-tinta sobre Céu. Sobe de 1 em 1, para em 95% até a resposta chegar ([ADR-0005](./adr/0005-progresso-da-geracao.md)) e só então vai a 100%. Os algarismos têm largura fixa.
- **Etapas:** a atual tem um anel de 22 px que se enche. Quando termina, o círculo se preenche e o check é desenhado em 260 ms. As que faltam ficam pontilhadas.

O leitor de tela anuncia só a troca de etapa. Com movimento reduzido, os valores mudam sem animação, de 20 em 20.

Os atalhos "Sou estudante" e "Busco o primeiro emprego" ficam junto da pergunta do cargo atual, e "Tenho uma vaga", junto da pergunta do cargo-alvo. O campo da vaga tem contador de caracteres e a ação "Remover vaga".

Sem chave de IA, o pedido da chave é o último balão da conversa, com "Conectar a chave de IA" como ação principal e "Mudar as respostas" ao lado. Referência: telas 1.4 a 1.8 do protótipo.

### 7.5 Seleção de provedor (RF-02)

Cada provedor é um cartão com a logo em cima, o nome e uma palavra de apoio (Claude, GPT, Grok, Gemini), todos numa linha só. As logos são as oficiais, numa cor só (Tinta; branco sobre a Noite), e decorativas para o leitor de tela. O provedor compatível, que não tem logo, usa o ícone de código. O cartão tem contorno Linha, porque o nome já o identifica, e o selecionado leva borda Azul-tinta de 2,5 px e fundo Céu claro. A chave salva aparece na faixa Noite, sempre mascarada, com a logo e o nome do provedor, modelo e data da validação.

O formulário tem até 660 px de largura e mostra só o necessário: provedor, chave e "Testar e salvar". O modelo fica recolhido em "Escolher o modelo", menos no provedor compatível, em que ele e a URL base aparecem antes da chave. Trocar de provedor limpa o modelo. As explicações sobre a chave ficam recolhidas abaixo do formulário.

Abaixo dos cartões, uma linha diz "O Gemini tem plano gratuito.". Com ele escolhido, o aviso sobre o uso dos dados (RF-02) aparece acima de "Testar e salvar", em texto, sem checkbox.

No celular, os cartões dão lugar ao dropdown do [§7.7](#77-acessibilidade-no-celular-rnf-17), com a logo do provedor escolhido dentro do campo. O plano gratuito do Gemini vem escrito na própria opção.

### 7.6 Bloqueios, entrevistas, portfólio, conta e perfil

- **Bloqueios (RF-06):** cada bloqueio tem topo Céu na severidade alta e `#E2E6EE` nas outras, com a severidade por escrito; dentro, os trechos das notas com data e o que fazer agora.
- **Entrevistas (RF-09):** a pergunta ocupa a faixa Noite, com um ponto por pergunta; a resposta e o feedback vêm abaixo. O resultado abre com a nota e a recomendação.
- **Portfólio (RF-10):** o texto editável é o principal; ao lado, os ajustes e as contagens de onde ele veio.
- **Configurações (RF-13):** Perfil, Chave de IA e Conta e dados têm o título "Configurações" e, logo abaixo, as três abas num trilho `#E2E6EE`, com a aba atual em cápsula branca. A frase da seção vem depois das abas. No celular, as abas ocupam a largura toda, sem trilho, e a atual tem um traço Azul-tinta embaixo.
- **Conta e dados (RF-11):** cartões numa coluna de até 860 px. Excluir pede o e-mail digitado antes do botão em Alerta.
- **Perfil (RF-18):** a faixa Noite traz as iniciais num círculo Céu, o nome, "Dev Pleno, a caminho de Tech Lead" e a linha do roadmap. Abaixo, "Sobre você" e "Seu momento hoje", com um só "Salvar perfil"; "Descartar mudanças" aparece quando algo mudou. Cada item da stack é uma cápsula Céu claro com botão para tirar. Referência: telas 8.4 e 4.10 do [protótipo](https://claude.ai/artifact/RthDkfVTE9mUL8phNkBPuR).

### 7.7 Acessibilidade no celular (RNF-17)

> Referência visual: [canvas de celular](https://claude.ai/artifact/L6ANsHsoQDt13rK3AZyd1X). Vale abaixo de 960 px.

- **Um só dropdown:** toda escolha de lista usa o mesmo componente, menos a fase do Roadmap no celular ([§7.3](#73-mapa-do-roadmap)): provedor, modelo, tipo, nível, fase e número de perguntas da entrevista, formato e tom do portfólio e status da skill. Por ser nativo, ele abre a lista do próprio aparelho e já funciona com leitor de tela.
- **Texto ampliado:** tamanhos de letra em `rem`, para acompanhar o tamanho escolhido no aparelho. Em 200%, nenhuma tela perde conteúdo nem rola para o lado. O zoom do navegador nunca é bloqueado.
- **Toque:** botões, links, campos e itens de menu têm área de pelo menos 44 × 44 px.
- **Barra inferior:** a aba atual muda de cor e de forma, com fundo Azul-tinta e ícone branco, além de `aria-current="page"`.
- **Caminho do roadmap no celular:** é uma lista na ordem de estudo, do primeiro tópico ao último, mesmo com o desenho subindo. Cada ponto é um botão com o passo, o estado e o título no nome acessível.
- **Folhas e tela da tarefa:** ao abrir, o foco vai para o título; ao fechar, volta a quem abriu. Esc fecha.

### 7.8 Visual no celular

> Referência visual: [canvas de celular](https://claude.ai/artifact/L6ANsHsoQDt13rK3AZyd1X). Vale abaixo de 960 px, nas telas internas.

O branco é a cor predominante, e o azul marca o que importa: caminho feito, ícones concluídos, botões e aba atual. O texto usa a Noite (`#14213F`), e o de apoio, Grafite ou `#41506F`.

| No computador | No celular |
|---|---|
| Fundo Chão | Branco |
| Faixa Noite | Branca, com texto Noite |
| Cartão com cantos de 26 px | Bloco de borda a borda, separado por uma linha de 1 px em `#D5DEEE` |
| Contorno `#7A8295` | `#7089BB` |
| Botão secundário `#E2E6EE` | Branco, com contorno Azul-tinta de 2 px |
| Bloco Céu | Céu claro |
| Balão e aviso em Chão | Azul-gelo (`#EEF5FF`) |

- **Tamanhos:** título de tela 1,125 rem; título principal 1,625 rem; título de bloco 1,125 a 1,1875 rem; texto 1 rem; apoio 0,875 rem. Botões de 48 px e topo de 52 px.
- **Estrutura:** topo, ação principal e barra inferior ficam parados, e só o conteúdo rola. A ação principal fica presa acima da barra quando a tela tem uma, menos no Painel, no Diário e no caminho, onde fica junto do conteúdo.
- **Folhas:** opções e formulários curtos sobem da borda de baixo, com o movimento do menu "Mais" ([§11](#11-movimento-e-transições)).
- **Painel (RF-12):** a fase inteira numa linha só, a tarefa de agora com "Continuar", as duas próximas em "Depois" e a última nota. O resto do painel vem abaixo.
- **Diário (RF-05):** abre com "O que você fez hoje?", a data, as tarefas ligadas, recolhidas, e o campo. As notas anteriores ficam numa linha do tempo, cada uma com a sua tarefa.
- **Toasts:** continuam em Noite.

## 8. Estados vazios

Toda tela interna que lista ou resume dados tem dois estados desenhados: **com dados** e **vazio** (conta nova). O vazio nunca é uma tela em branco; ele ensina o próximo passo.

Anatomia, nesta ordem:

1. Cartão com borda tracejada, a mesma das propostas: ali ainda não há nada da pessoa.
2. Título de 21/28 px que diz o que falta ou o que aparece ali.
3. Uma ou duas frases dizendo o motivo e o que a pessoa ganha.
4. **Uma** ação principal. Se a ação depende de outra tela, é um link para ela; se não puder ser feita ainda, o botão aparece desativado e a frase explica o que falta.
5. Quando ajuda a entender, uma prévia de exemplo, sempre com a palavra **Exemplo** no título. Dados inventados nunca aparecem sem essa marca.

| Tela | Estado vazio |
|---|---|
| Painel | Primeiros passos "N de 4", prévia de roadmap de exemplo e o que abre depois (RF-12) |
| Roadmap | Explica o que é, botão "Criar roadmap" e três cartões: Tópicos, Skills, Soft skills |
| Diário | Formulário já utilizável, perguntas que ajudam a começar e a dica de que 3 notas bastam para a IA analisar |
| Bloqueios | Progresso "0 de 3 notas", "Escrever nota" como ação e "Analisar progresso" desativado |
| Skills | Checklist de exemplo e os três status explicados |
| Entrevista | Sem roadmap ativo: "Crie o roadmap primeiro", o botão "Criar roadmap" e um exemplo de pergunta com feedback. Com roadmap ativo: formulário utilizável. Nos dois, histórico vazio com o que se recebe no fim |
| Portfólio | Abas e botão desativados, contadores zerados e link para o roadmap |

## 9. Tour guiado

> Referência visual do tour, das notificações e dos toasts: seções 4 e 9 do [protótipo](https://claude.ai/artifact/RthDkfVTE9mUL8phNkBPuR). Comportamento no RF-16 e no RF-17.

- **Fundo:** `#0A1022` a 66% sobre a tela toda, com um recorte arredondado e um contorno branco de 3 px em volta do item da vez.
- **Cartão:** branco, até 424 px, raio de 26 px, ao lado do item e com uma seta para ele; sem espaço ao lado, vai para baixo ou para cima. Traz título, uma ou duas frases, um exemplo pequeno quando ajuda, "2 de 8", "Pular", "Voltar" e "Próximo".
- **Movimento** ([§11](#11-movimento-e-transições)): abrir leva 250 ms; entre passos, o recorte e o cartão deslizam em 280 ms, e o texto entra logo depois. Pelo teclado, a troca é imediata. Com movimento reduzido, só opacidade.
- **Acessibilidade:** `role="dialog"` com `aria-modal`, o resto da tela em `inert`, e o passo anunciado por leitor de tela.

## 10. Notificações e toasts

| Elemento | Especificação |
|---|---|
| Toast | Fundo Noite, texto branco, contorno de 1,5 px `#4B5D8A` para não sumir sobre a faixa Noite, raio de 24 px, 420 px de largura, no topo à direita, com o mais novo em cima; abaixo de 900 px, ocupa a largura da tela |
| Toast de erro | Fundo branco, borda de 2 px em Alerta e `role="alert"`; os outros usam `aria-live="polite"` |
| Movimento do toast | Entra de cima para baixo e sai para cima, em 400 ms; com movimento reduzido, só opacidade |
| Contador no menu | Cápsula Azul-tinta com número branco ao lado de "Notificações"; some no zero |
| Painel | Branco, 440 px, raio de 26 px, ao lado do menu. É a exceção à regra de cartão sem sombra, porque flutua sobre a tela |
| Item não lido | Título em peso 600, ícone sobre Céu claro e ponto Azul-tinta, com "Não lida" para leitor de tela |
| Lista | Agrupada em Hoje, Esta semana e Antes |
| Vazio | "Nenhuma notificação por enquanto" e o que chega ali |

## 11. Movimento e transições

> Referência visual: tela 9.5 do [protótipo](https://claude.ai/artifact/RthDkfVTE9mUL8phNkBPuR), com um botão para rever cada movimento. No celular, o menu "Mais" está no [canvas de celular](https://claude.ai/artifact/L6ANsHsoQDt13rK3AZyd1X).

O movimento mostra de onde a coisa veio ou o que mudou. Quanto mais rara a ação, mais tempo ele pode levar.

| Quando | Movimento | Duração |
|---|---|---|
| Trocar de tela pelo menu | Só o conteúdo aparece; o menu fica parado | 240 ms |
| Avançar ou voltar num fluxo | A próxima etapa entra 24 px da direita; a anterior, 24 px da esquerda | 450 ms |
| Entrar no app ou sair dele | A tela inteira aparece | 400 ms |
| Janela | O fundo escurece e a janela vai de 97% a 100% | Abre em 360 ms, fecha em 240 ms |
| Menu "Mais" no celular | Sobe da borda de baixo e desce por ela | Abre em 480 ms, fecha em 320 ms |
| Calendário do campo de data | Vai de 97% a 100%, a partir do campo | Abre em 300 ms, fecha em 200 ms |
| Painel de notificações | Vai de 97% a 100%, a partir do sino | Abre em 300 ms, fecha em 200 ms |
| Bloco que abre no lugar (tarefa, edição, ajuste de datas) | Desce 6 px a partir do botão | Abre em 320 ms, fecha na hora |
| Mensagem de erro ou texto que troca no lugar | Só aparece | 240 ms |
| Conversa | A mensagem sobe 8 px; a resposta começa 180 ms depois | 380 ms |
| Fase concluída | Sobe 12 px e vai de 98% a 100% | 650 ms |
| Tarefa marcada ou fase aceita | Só a cor muda | 220 ms na tarefa, 360 ms no cartão da fase |
| Tarefa no celular | A tela da tarefa entra pela direita, como num fluxo | 450 ms |
| Tarefa concluída no celular | O trecho novo do caminho é desenhado, 250 ms depois de a tela voltar | 900 ms |

Progresso da geração no [§7.4](#74-conversa-de-roadmap-rf-03), tour no [§9](#9-tour-guiado) e toasts no [§10](#10-notificações-e-toasts).

- **Fluxos com direção:** entrada na conta, conversa, chave de IA, rascunho, roadmap e portfólio da fase. Fora deles, trocar de tela segue a regra do menu.
- **Curvas:** `cubic-bezier(.33, 1, .68, 1)` no que entra ou sai pela tabela acima; `cubic-bezier(.32, .72, 0, 1)` no menu "Mais"; `linear` no que se enche com o tempo; `ease` nas cores.
- **Propriedades:** só cor, opacidade e, para posição e escala, `transform`, `translate` ou `scale`. Nunca largura, altura ou margem.
- **Sem espera:** o conteúdo já responde a clique e recebe o foco enquanto se move. Abrir uma tela pelo endereço ou recarregar não anima.
- **Teclado:** telas, janelas, menus e blocos trocam na hora. A conversa continua animada.
- **Movimento reduzido:** nada se desloca nem muda de tamanho; só a opacidade muda, em até 240 ms.
