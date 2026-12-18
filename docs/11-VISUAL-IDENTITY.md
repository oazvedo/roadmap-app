# 11 — Identidade Visual

> Decisão registrada em [ADR-0009](./adr/0009-identidade-visual-sinal.md). Vale para todas as telas do app.
> Referência visual: protótipo do RF-01, telas "Hero — paleta Sinal" e "Cadastro — hero Sinal" ([canvas](https://claude.ai/artifact/RhcvWmzadpTD2HL8V6cFPx), acesso restrito).
> Aplicação técnica (tema do Untitled UI, fontes) fica no plano do RF-01. Este documento diz **o que** a interface deve ser, não como o código faz.

## 1. Conceito

Um app de carreira **para a área de tecnologia**: visual técnico, claro e direto, com cara de ferramenta de dev e não de site corporativo. Fundo claro de papel técnico, texto em tinta quase preta e um único laranja de sinal para guiar a ação.

## 2. Paleta Sinal (regra 60/30/10)

| Papel | Nome | HEX | Uso |
|---|---|---|---|
| Principal (60%) | Papel Técnico | `#F7F7F5` | Fundo das páginas |
| Secundária (30%) | Tinta Carbono | `#111111` | Texto principal, logo, ícones, elementos de estrutura |
| Destaque (10%) | Laranja Sinal | `#FF5A1F` | **Só** botão primário, sublinhado de links, uma palavra de realce no título, anel de foco |

Cores de apoio:

| Token | HEX | Uso |
|---|---|---|
| Superfície | `#FFFFFF` | Cartões, campos, modais |
| Texto secundário | `#5C5C5C` | Descrições, dicas, rótulos auxiliares |
| Borda de campo | `#8A8A85` | Contorno de inputs, selects e checkboxes |
| Borda sutil | `#D4D4D0` | Cartões, divisórias e grade de fundo (decorativa) |
| Laranja hover | `#F04A0E` | Botão primário com o mouse em cima |
| Laranja como texto | `#C2410C` | Quando o realce é texto (o `#FF5A1F` não passa no contraste como texto) |
| Erro | `#B42318` (texto), `#D92D20` (ícone, borda) | Mensagens e campos com erro |
| Sucesso | `#067647` (texto), `#17B26A` (ícone) | Confirmações |

Regras:
- O laranja é raro de propósito: no máximo **um** botão primário por tela.
- Botão primário: fundo `#FF5A1F`, **texto `#111111`** (texto branco não passa no contraste).
- Nada de gradiente, sombra colorida ou segunda cor de destaque.
- O roxo padrão do Untitled UI deixa de existir no app.
- **Só tema claro no MVP.** Tema escuro fica para depois do MVP.

### 2.1 Contraste (WCAG 2.1 AA, RNF-17)

| Par | Contraste | Mínimo |
|---|---|---|
| `#111111` sobre `#F7F7F5` | 17,6:1 | 4,5:1 |
| `#5C5C5C` sobre `#F7F7F5` | 6,2:1 | 4,5:1 |
| `#111111` sobre `#FF5A1F` (botão) | 6,1:1 | 4,5:1 |
| `#111111` sobre `#F04A0E` (botão, hover) | 5,1:1 | 4,5:1 |
| `#C2410C` sobre `#F7F7F5` | 4,8:1 | 4,5:1 |
| `#B42318` sobre `#FFFFFF` (erro) | 6,6:1 | 4,5:1 |
| `#8A8A85` sobre `#FFFFFF` (borda de campo) | 3,5:1 | 3:1 |

Cor nova ou par novo só entra com o contraste medido nesta tabela.

## 3. Tipografia

| Papel | Fonte | Peso | Exemplo de uso |
|---|---|---|---|
| Títulos | Space Grotesk | 600–700, espaçamento −0,02 a −0,03 em | Título do hero, título de cartão e de página |
| Texto | Inter | 400–600 | Parágrafos, campos, botões |
| Rótulos técnicos | JetBrains Mono | 400–500 | Comentário acima do título, prévias de roadmap, dados (datas, contagens, IDs) |

| Estilo | Tamanho / altura de linha |
|---|---|
| Título do hero | 58 / 62 px (telas estreitas: 36 / 42 px) |
| Título de cartão ou página | 26 / 34 px |
| Texto grande | 18 / 28 px |
| Texto | 16 / 24 px |
| Rótulo e dica | 14 / 20 px |
| Rótulo técnico (mono) | 13 / 20 px |

Texto de interface em pt-BR, com acentos, em frases curtas e na segunda pessoa ("Informe seus dados").

## 4. Elementos de marca

- **Logo:** quadrado laranja (`#FF5A1F`, cantos de 8 px) com uma seta de caminho em `#111111`, seguido do nome `career/roadmap` em Space Grotesk, com a `/` no laranja de texto. O nome do produto continua **Career Roadmap AI** em títulos de página e textos.
- **Grade de fundo:** linhas de 1 px em `rgba(17,17,17,.05)` a cada 48 px, só no fundo das páginas públicas (login, cadastro). Dentro do app o fundo é liso.
- **Comentário técnico:** acima do título do hero, em JetBrains Mono e laranja de texto, no formato `// progressão de carreira para devs`.
- **Janela de terminal:** prévias de dados do produto aparecem numa caixa com borda sutil, três pontos no topo e linhas em fonte mono com marcadores `✓` (feito), `▸` (em andamento) e `○` (próximo). Sempre identificadas como exemplo quando não forem dados do usuário.

## 5. Componentes

| Elemento | Especificação |
|---|---|
| Cantos | Cartões 16 px; campos e botões 8 px; selos 999 px |
| Cartão | Fundo `#FFFFFF`, borda sutil, sombra `0 1px 2px rgba(17,17,17,.06), 0 16px 40px rgba(17,17,17,.08)` |
| Botão primário | Altura 44 px, fundo laranja, texto `#111111` 16 px peso 600 |
| Botão secundário | Altura 44 px, fundo transparente, borda sutil, texto `#111111`; hover troca a borda para laranja |
| Botão desativado | Fundo transparente, borda sutil, texto `#5C5C5C`, cursor de bloqueio |
| Campo | Altura 44 px, fundo branco, borda de campo; foco: borda laranja e anel `0 0 0 4px rgba(255,90,31,.25)` |
| Campo com erro | Borda `#D92D20`, mensagem abaixo em `#B42318` com `role="alert"`, campo com `aria-invalid` |
| Link | Texto `#111111` peso 700, sublinhado laranja de 2 px afastado 4 px |
| Foco visível | Contorno de 2 px laranja afastado 2 px em todo elemento interativo |

Os componentes continuam sendo os do Untitled UI ([08](./08-FRONTEND-ARCHITECTURE.md)); muda o tema, não a biblioteca.

## 6. Layout das telas públicas (login e cadastro)

Layout **hero com cartão**:

```text
┌──────────────────────────────────────────────────────────────┐
│ [logo] career/roadmap                     [Criar conta|Entrar]│  cabeçalho, borda inferior sutil
├──────────────────────────────────────────────────────────────┤
│  // comentário técnico                  ┌──────────────────┐ │
│  Título grande com a última             │ Título do cartão │ │
│  palavra em laranja.                    │ texto de apoio   │ │
│  Parágrafo de apoio (até 2 linhas)      │ [ campos ]       │ │
│  ┌ janela de terminal (exemplo) ┐       │ [ botão laranja ]│ │
│  └──────────────────────────────┘       │ link p/ outra tela│ │
│                                         └──────────────────┘ │
└──────────────────────────────────────────────────────────────┘
```

- Conteúdo com largura máxima de 1200 px e margens de 48 px; cartão com até 420 px de largura e 40 px de espaçamento interno.
- O botão do cabeçalho leva à outra tela: "Criar conta" no login, "Entrar" no cadastro.
- **Telas estreitas (abaixo de 960 px):** a janela de terminal some, o título do hero cai para 36 px e o cartão vem logo depois do título, ocupando a largura toda.

| Tela | Título do hero | Título do cartão | Texto de apoio do hero |
|---|---|---|---|
| Login | Do cargo atual ao cargo que você **quer.** | Entre na sua conta | Roadmap em fases, notas diárias e entrevistas simuladas, rodando com a sua própria chave de IA. |
| Cadastro | Comece pelo cargo que você **quer.** | Crie sua conta | Crie a conta, conecte a sua chave de IA e receba um roadmap em fases para o seu objetivo. |

### 6.1 Estados e mensagens (RF-01)

| Tela | Situação | O que aparece |
|---|---|---|
| Login | Campos vazios | "Informe o e-mail e a senha." |
| Login | E-mail ou senha errados | "E-mail ou senha incorretos." (mesma mensagem nos dois casos, para não revelar quais e-mails existem); a senha é limpa |
| Login | 5 falhas em 15 minutos | Aviso "Muitas tentativas sem sucesso. Por segurança, o login está bloqueado por 15 minutos." e botão desativado |
| Login | Enviando | Botão com indicador de carregando e desativado |
| Cadastro | E-mail inválido | "Informe um e-mail válido." |
| Cadastro | E-mail já cadastrado | "Este e-mail já está em uso." |
| Cadastro | Senha | Dica fixa "Mínimo de 10 caracteres", cinza; fica verde ao atingir 10 e vermelha se enviar com menos |
| Cadastro | Política de Privacidade | Checkbox obrigatório "Li e aceito a Política de Privacidade…"; sem ele: "Para criar a conta, aceite a Política de Privacidade." |
| Cadastro | Conta criada | Leva à configuração da chave de IA (RF-02) |

Campos: e-mail (`autocomplete="email"`) e senha (`current-password` no login, `new-password` no cadastro), com botão de mostrar/ocultar senha com `aria-label`.

## 7. Telas internas do app

> Referência visual: protótipo das telas internas, com e sem dados ([canvas](https://claude.ai/artifact/RthDkfVTE9mUL8phNkBPuR), acesso restrito).

Seguem a mesma paleta, tipografia e componentes das telas públicas, sem a grade de fundo.

### 7.1 Estrutura

- **Casca:** menu lateral de 240 px (fundo `#FFFFFF`, borda sutil à direita) e área de conteúdo com fundo liso `#F7F7F5` e espaçamento de 32 px por 40 px.
- **Largura útil:** até **1480 px**, pensada para telas de 1920 px. Abaixo de 960 px o menu empilha em cima do conteúdo.
- **Cabeçalho da tela:** comentário técnico em mono e laranja de texto (`// diário de progresso`), título de 26/34 px e, quando ajuda, um parágrafo de até 640 px.
- **Duas colunas:** conteúdo principal (3 partes) e coluna lateral (2 partes), com 24 px entre elas. A lateral traz contexto da própria tela (resumo, histórico, prévia), nunca enfeite. Abaixo de 960 px a lateral desce para baixo do principal.
- **Cartões:** os do [§5](#5-componentes), com sombra. Só uma ação primária laranja por tela.

### 7.2 Progresso

- Barras de progresso usam `#111111` sobre a trilha `#D4D4D0`, nunca laranja: o laranja fica reservado à ação primária.
- Toda barra tem `role="progressbar"` com `aria-valuenow`, `aria-valuemin`, `aria-valuemax` e `aria-label`, e mostra a porcentagem em mono.
- Cada skill do checklist tem a sua barra fina (6 px) com a porcentagem à direita (RF-07).

### 7.3 Roadmap em trilha

Fases numeradas numa linha vertical contínua. O nó de cada fase tem 40 px: preenchido com `✓` quando concluída, contorno escuro de 2 px quando em andamento, contorno claro quando proposta. O trecho de linha abaixo de uma fase concluída é escuro; os demais são `#D4D4D0`. Cada cartão de fase mostra os grupos Tópicos, Skills e Soft skills como selos em mono.

### 7.4 Conversa de roadmap (RF-03)

Cartão de conversa com balões: a IA em `#F7F7F5` com borda sutil, a pessoa em `#111111` com texto `#F7F7F5`. O campo de resposta fica fixo na base do cartão. Durante a geração, a barra de progresso e a etapa atual aparecem como uma mensagem da IA, com botão "Cancelar". Ao terminar, a IA resume o resultado e oferece "Ver o meu roadmap".

### 7.5 Seleção de provedor (RF-02)

Cada provedor é um cartão com ícone de 40 px num quadrado de borda sutil, nome e descrição curta. O selecionado leva borda `#111111` e fundo `#F7F7F5`.

## 8. Estados vazios

Toda tela interna que lista ou resume dados tem dois estados desenhados: **com dados** e **vazio** (conta nova). O vazio nunca é uma tela em branco; ele ensina o próximo passo.

Anatomia, nesta ordem:

1. Comentário técnico em mono cinza, dizendo a situação (`// histórico vazio`).
2. Título de 26/34 px que diz o que falta ou o que aparece ali.
3. Uma ou duas frases dizendo o motivo e o que a pessoa ganha.
4. **Uma** ação principal. Se a ação depende de outra tela, é um link para ela; se não puder ser feita ainda, o botão aparece desativado e a frase explica o que falta.
5. Quando ajuda a entender, uma prévia de exemplo, em janela de terminal ou cartão tracejado, sempre com o selo **exemplo**. Dados inventados nunca aparecem sem o selo.

| Tela | Estado vazio |
|---|---|
| Painel | Primeiros passos "N de 4", prévia de roadmap de exemplo e o que abre depois (RF-12) |
| Roadmap | Explica o que é, botão "Criar roadmap" e três cartões: Tópicos, Skills, Soft skills |
| Diário | Formulário já utilizável, perguntas que ajudam a começar e a dica de que 3 notas bastam para a IA analisar |
| Bloqueios | Progresso "0 de 3 notas", "Escrever nota" como ação e "Analisar progresso" desativado |
| Skills | Checklist de exemplo e os três status explicados |
| Entrevista | Formulário utilizável e histórico vazio com o que se recebe no fim |
| Portfólio | Abas e botão desativados, contadores zerados e link para o roadmap |
