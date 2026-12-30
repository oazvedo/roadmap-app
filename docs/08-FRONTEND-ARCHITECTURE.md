# 08 — Arquitetura do Frontend (React)

> Decisões registradas em [ADR-0001](./adr/0001-stack.md) (stack), [ADR-0002](./adr/0002-idioma-do-codigo.md) (código em português) e [ADR-0012](./adr/0012-identidade-visual-rampa.md) (identidade visual).
> Cores, tipografia, componentes e layout das telas seguem [11 — Identidade Visual](./11-VISUAL-IDENTITY.md).
> Arquitetura **baseada em features** (*feature-based architecture*): o código é agrupado pelo que ele faz para o usuário (roadmaps, notas, skills...), não pelo tipo de arquivo.

## 1. Stack

| Item | Escolha | Observação |
|---|---|---|
| Linguagem | TypeScript (`strict: true`) | |
| Build | Vite | |
| UI | React | |
| Componentes | [Untitled UI React](https://www.untitledui.com/react) | Componentes open-source sobre Tailwind CSS e React Aria (acessibilidade pronta, ajuda no RNF-17). Os componentes são **copiados para o projeto** pela CLI, não importados de um pacote fechado |
| Ícones | `@untitledui/icons` | Mesma família visual dos componentes |
| Estilo | Tailwind CSS (versão exigida pelo Untitled UI) | Sem CSS-in-JS. Tema com a identidade Rampa ([11](./11-VISUAL-IDENTITY.md)), não o roxo padrão |
| Rotas | React Router | |
| Estado do servidor | TanStack Query | Cache, loading/erro, paginação, invalidação |
| Formulários | Estado e validação local por feature | React Hook Form e Zod não fazem parte das dependências atuais; considerar adoção quando houver formulários que justifiquem essa camada |
| Testes | Vitest + Testing Library + MSW (mock de HTTP) | |
| Lint/format | ESLint 9 + Prettier | O ESLint 10 ainda não é aceito pelas dependências do plugin de fronteiras |

Setup do Untitled UI (confira o comando atual na documentação oficial antes de rodar):

```bash
npx untitledui@latest init frontend --vite --yes   # projeto Vite com Tailwind e tema (usado uma vez, no M1)
cd frontend && npx untitledui@latest add select modal table pagination
```

O `init` traz o starter kit com todos os componentes. Ficam no projeto só os componentes em uso; os demais entram com `add` quando uma tela precisar.

## 2. Estrutura de pastas

```text
frontend/
  src/
    app/                        # inicialização: o que monta a aplicação
      main.tsx
      App.tsx
      rotas.tsx                 # todas as rotas, apontando para as páginas das features
      provedores.tsx            # QueryClientProvider, RouterProvider, tema
      layouts/                  # LayoutApp (menu lateral, cabeçalho), LayoutAutenticacao
    types/                      # tipos globais (variáveis de ambiente do Vite)
    providers/ styles/ utils/   # apoio ao Untitled UI (gerado pela CLI): tema, CSS global, cx
    components/                 # Untitled UI (gerado pela CLI, nomes em inglês). Design system, sem regra de negócio
      base/                     # button, input, select, badge...
      application/              # table, modal, pagination, empty-state...
      foundations/
    compartilhado/              # código reutilizado por várias features
      api/
        cliente-http.ts         # fetch com URL base, credenciais, tratamento de erro padrão
        erro-api.ts
        idempotencia.ts         # gera e guarda Idempotency-Key por tentativa
        paginacao.ts            # tipos RequisicaoPagina / ResultadoPaginado
      componentes/              # composições genéricas: ListaPaginada, EstadoErro, EstadoCarregando
      hooks/
      utils/                    # formatação de datas, utilitários
    features/
      autenticacao/             # RF-01
      chave-ia/                 # RF-02
      roadmaps/                 # RF-03, RF-04
      notas/                    # RF-05
      bloqueios/                # RF-06
      skills/                   # RF-07, RF-08
      entrevistas/              # RF-09
      portfolio/                # RF-10
      painel/                   # RF-12 (primeiros passos e resumo)
      conta/                    # RF-11 (exportar e excluir conta)
  tests/                        # setup do Vitest, handlers do MSW
```

### 2.1 Dentro de uma feature

```text
features/roadmaps/
  api/
    roadmaps-api.ts             # funções que chamam o backend (buscarRoadmap, gerarRoadmap...)
  hooks/
    use-roadmap.ts              # useQuery / useMutation do TanStack Query
    use-gerar-roadmap.ts
  componentes/
    CartaoFase.tsx
    ListaFases.tsx
    FormularioGerarRoadmap.tsx
  paginas/
    PaginaRoadmap.tsx           # tela ligada a uma rota
    PaginaNovoRoadmap.tsx
  validacao.ts                  # validações locais para feedback rápido
  tipos.ts                      # tipos da feature (Roadmap, Fase, StatusFase...)
  index.ts                      # API pública da feature (o que outras partes podem importar)
```

## 3. Regras de dependência

```text
app  ──►  features  ──►  compartilhado  ──►  components (Untitled UI)
```

1. `app` importa as **páginas** das features para montar as rotas. Páginas são importadas diretamente de `paginas/` para permitir divisão por rota no build; os demais símbolos públicos continuam sendo importados via `index.ts`.
2. Uma feature **não importa arquivos internos de outra feature**. Se precisar de algo, importa do `index.ts` dela. Se muitas features precisam, o código vai para `compartilhado`.
3. `compartilhado` e `components` **nunca** importam de `features`.
4. Regra garantida por lint (`eslint-plugin-boundaries`, em `frontend/eslint.config.js`) no QG-01.

## 4. Responsabilidades

| Pasta | Faz | Não faz |
|---|---|---|
| `api/` | Monta URL, chama `clienteHttp`, retorna dados tipados | Estado, JSX |
| `hooks/` | `useQuery`/`useMutation`, chaves de cache, invalidação | Chamar `fetch` direto |
| `componentes/` | Exibe dados e emite eventos (props entram, callbacks saem) | Chamar API, regra de negócio |
| `paginas/` | Junta hooks e componentes de uma tela; trata carregando/erro/vazio | Lógica de HTTP |
| `validacao.ts` | Validação local dos dados do formulário | Regra de negócio autoritativa, que fica no backend |

Regra de negócio é do backend. O frontend valida formulário para dar feedback rápido, mas a validação que vale é a do servidor.

## 5. Guia de legibilidade (obrigatório)

Mesma filosofia do backend ([07 §6](./07-BACKEND-ARCHITECTURE.md#6-guia-de-legibilidade-obrigatório)): código óbvio para um dev júnior/pleno.

1. **Componentes e funções com `function`**, não arrow function atribuída a `const`.
2. **Handlers nomeados** (`function aoAceitarFase()`) em vez de lógica dentro do JSX. Arrow inline só para repassar um argumento: `onClick={() => aoAceitar(fase.id)}`.
3. Sem cadeias longas de `.filter().map().reduce()`; se passar de dois passos, use variáveis intermediárias com nome ou um `for...of`.
4. Sem ternários aninhados no JSX. Use `if` com retorno antecipado ou um componente separado.
5. Tipos explícitos em props (`type PropsCartaoFase = {...}`), sem `any`.
6. **Nomes em português** (§5.1); textos da interface em pt-BR.
7. Um componente por arquivo; arquivo com nome do componente (`CartaoFase.tsx`). Hooks e funções em `kebab-case.ts`.
8. Componentes pequenos: se passar de ~150 linhas, dividir.
9. Sem número ou string mágica: constantes nomeadas (`const TAMANHO_PADRAO_PAGINA = 20`).

### 5.1 Nomes em português

| Elemento | Convenção | Exemplo |
|---|---|---|
| Componente | `PascalCase`, substantivo primeiro | `CartaoFase`, `ListaNotas`, `FormularioChaveIa`, `PaginaRoadmap` |
| Tipo de props | `Props` + componente | `PropsCartaoFase` |
| Hook | prefixo `use` obrigatório (regra do React) + português | `useRoadmap`, `useCriarNota`, `useListarNotas` |
| Função, variável | `camelCase` | `buscarRoadmap`, `fasesVisiveis` |
| Handler interno | `ao` + ação | `aoAceitarFase`, `aoEnviarFormulario` |
| Prop de callback dos nossos componentes | `ao` + ação | `aoAceitar`, `aoExcluir` |
| Booleano | pergunta | `estaCarregando`, `foiAceita`, `temChaveIa` |
| Constante | `SCREAMING_SNAKE_CASE` | `TAMANHO_PADRAO_PAGINA` |
| Pastas e arquivos | português | `componentes/`, `paginas/`, `use-criar-nota.ts` |

Regras:
- **Sem acentos nem `ç`** em identificadores e nomes de arquivo.
- **Continuam em inglês:** palavras da linguagem, APIs do React e das bibliotecas (`useState`, `useQuery`, `onClick`, `children`, `className`), props dos componentes do Untitled UI, a pasta `components/` gerada pela CLI, siglas e termos técnicos consagrados (`api`, `id`, `http`, `byok`, `ia`/`llm`).
- **Termos do domínio** seguem o glossário do [01 §9](./01-VISION-AND-SCOPE.md#9-glossário).
- **Campos que vêm da API** mantêm o nome do contrato JSON (ver [10 §5](./10-PRACTICES.md#5-paginação-obrigatória)); se quiser outro nome na tela, converta na pasta `api/` da feature.

### 5.2 Exemplo

**Evitar:**

```tsx
export const PhaseList = ({ phases, onAccept }: Props) => (
  <ul>
    {phases.filter(p => p.status !== "rejected").map(p => (
      <li key={p.id}>{p.status === "proposed" ? <Button onClick={() => onAccept(p.id)}>Aceitar</Button> : p.status === "accepted" ? <Badge>Aceita</Badge> : null}</li>
    ))}
  </ul>
);
```

**Preferir:**

```tsx
type PropsListaFases = {
  fases: Fase[];
  aoAceitar: (faseId: string) => void;
};

export function ListaFases({ fases, aoAceitar }: PropsListaFases) {
  const fasesVisiveis = fases.filter(estaVisivel);

  return (
    <ul>
      {fasesVisiveis.map((fase) => (
        <li key={fase.id}>
          <AcaoFase fase={fase} aoAceitar={aoAceitar} />
        </li>
      ))}
    </ul>
  );
}

function estaVisivel(fase: Fase): boolean {
  return fase.status !== "rejected";
}

type PropsAcaoFase = {
  fase: Fase;
  aoAceitar: (faseId: string) => void;
};

function AcaoFase({ fase, aoAceitar }: PropsAcaoFase) {
  function aoClicarAceitar() {
    aoAceitar(fase.id);
  }

  if (fase.status === "proposed") {
    return <Button onClick={aoClicarAceitar}>Aceitar</Button>;
  }

  if (fase.status === "accepted") {
    return <Badge>Aceita</Badge>;
  }

  return null;
}
```

## 6. Chamadas à API

```ts
// features/notas/api/notas-api.ts
export async function listarNotas(pagina: RequisicaoPagina): Promise<ResultadoPaginado<Nota>> {
  const query = montarQueryPagina(pagina);
  return clienteHttp.get<ResultadoPaginado<Nota>>(`/notes?${query}`);
}

export async function criarNota(entrada: EntradaCriarNota, chaveIdempotencia: string): Promise<Nota> {
  return clienteHttp.post<Nota>("/notes", entrada, { chaveIdempotencia });
}
```

```ts
// features/notas/hooks/use-criar-nota.ts
type VariaveisCriarNota = {
  entrada: EntradaCriarNota;
  chaveIdempotencia: string; // gerada no envio do formulário, reaproveitada em retries
};

export function useCriarNota() {
  const queryClient = useQueryClient();

  function enviarCriacaoNota(variaveis: VariaveisCriarNota) {
    return criarNota(variaveis.entrada, variaveis.chaveIdempotencia);
  }

  function invalidarNotas() {
    return queryClient.invalidateQueries({ queryKey: chavesNotas.todas });
  }

  return useMutation({
    mutationFn: enviarCriacaoNota,
    onSuccess: invalidarNotas,
  });
}
```

- Toda lista usa paginação (ver [10 §5](./10-PRACTICES.md#5-paginação-obrigatória)); componentes de lista sempre exibem controles de página.
- Todo `POST` que cria algo envia `Idempotency-Key`, gerada **uma vez por tentativa de envio** e reaproveitada em retries (ver [10 §6](./10-PRACTICES.md#6-idempotência-obrigatória)).
- Erros da API (`{ error: { code, message } }`) viram `ErroApi`; a tela mostra a `message` em pt-BR.
- A chave BYOK nunca é guardada no estado do frontend após o envio; o formulário limpa o campo, salvo enquanto a pessoa pode confirmar "Salvar mesmo assim" (RNF-02).
- Geração de roadmap e entrevista usam streaming (SSE) com estado de progresso e botão de cancelar (RNF-06, RNF-08).

## 7. Estados de tela obrigatórios

Toda página que carrega dados trata: **carregando**, **erro** (com "Tentar novamente"), **vazio** (com CTA) e **sem chave de IA** quando a função depende de LLM (RF-02: "Configure sua chave de IA para continuar").

## 8. Testes

| Tipo | Onde | O que cobre |
|---|---|---|
| Componente | ao lado do arquivo: `CartaoFase.test.tsx` | Renderização, interação, acessibilidade básica (buscar por *role* e texto) |
| Hook/serviço | `use-criar-nota.test.ts` | Chamada certa à API (MSW), envio de `Idempotency-Key`, paginação |
| Página | `PaginaRoadmap.test.tsx` | Estados de carregando/erro/vazio e fluxo principal |

- Descrições dos testes em português: `it("mostra o botão Aceitar quando a fase está proposta")`.
- Testes buscam elementos como o usuário enxerga (`getByRole("button", { name: "Aceitar" })`), não por classe CSS.
