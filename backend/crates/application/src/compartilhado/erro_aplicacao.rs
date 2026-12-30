use domain::bloqueios::MotivoSemAnalise;
use domain::ia::ErroIa;
use domain::notas::ErroNota;
use domain::roadmaps::{ErroConteudoRoadmap, ErroPedidoRoadmap, ErroTrilha};
use domain::usuarios::ErroUsuario;

use crate::ia::ErroLlm;

use super::ErroRepositorio;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ErroAplicacao {
    #[error(transparent)]
    Validacao(#[from] ErroUsuario),
    #[error(transparent)]
    ValidacaoIa(#[from] ErroIa),
    #[error(transparent)]
    TesteChaveFalhou(ErroLlm),
    #[error("Nenhuma chave de IA configurada.")]
    ConfigIaNaoEncontrada,
    #[error("Configure sua chave de IA para continuar")]
    IaNaoConfigurada,
    #[error(transparent)]
    PedidoRoadmap(#[from] ErroPedidoRoadmap),
    #[error(transparent)]
    Nota(#[from] ErroNota),
    #[error("Nota não encontrada.")]
    NotaNaoEncontrada,
    #[error("Skill não encontrada.")]
    SkillNaoEncontrada,
    #[error("Bloqueio não encontrado.")]
    BloqueioNaoEncontrado,
    #[error("Essa sugestão não está mais neste bloqueio.")]
    SugestaoNaoEncontrada,
    #[error("A fase atual já tem o máximo de 15 tarefas.")]
    FaseCheia,
    #[error("Aceite uma fase do seu roadmap para adicionar tarefas.")]
    SemFaseAtual,
    #[error("A tarefa já foi começada ou tem notas, então fica no roadmap.")]
    TarefaEmUso,
    #[error(transparent)]
    Analise(#[from] ErroAnalise),
    #[error(transparent)]
    Trilha(#[from] ErroTrilha),
    #[error("Você já tem um roadmap ativo. Confirme para arquivá-lo e seguir com este.")]
    OutroRoadmapAtivo,
    #[error("Revise a {0}.")]
    ConteudoFase(#[from] ErroConteudoRoadmap),
    #[error("Há uma tarefa ou skill que não é desta fase.")]
    ItemDeOutraFase,
    #[error("A instrução pode ter até 500 caracteres.")]
    InstrucaoLonga,
    #[error("Esta fase mudou em outra aba. Compare com o que você escreveu antes de salvar.")]
    FaseMudou,
    #[error("Informe o modelo nas configurações de IA.")]
    ModeloNaoInformado,
    #[error("{}", .0.mensagem_em_uso())]
    FalhaIa(ErroLlm),
    #[error("Não foi possível gerar o roadmap. Tente novamente.")]
    GeracaoFalhou,
    #[error("Já existe um roadmap sendo gerado. Espere terminar para gerar outro.")]
    GeracaoEmAndamento,
    #[error("Envie o cabeçalho Idempotency-Key com um UUID.")]
    ChaveIdempotenciaInvalida,
    #[error("Este pedido ainda está sendo processado.")]
    RequisicaoEmAndamento,
    #[error("Esta Idempotency-Key já foi usada em outro pedido.")]
    ChaveIdempotenciaReutilizada,
    #[error("Roadmap não encontrado.")]
    RoadmapNaoEncontrado,
    #[error("Página inválida: comece em 1 e peça até 100 itens.")]
    PaginacaoInvalida,
    #[error("Filtro inválido.")]
    FiltroInvalido,
    #[error("É preciso aceitar a Política de Privacidade.")]
    AceitePrivacidadeObrigatorio,
    #[error("Este e-mail já está em uso")]
    EmailEmUso,
    #[error("E-mail ou senha incorretos.")]
    CredenciaisInvalidas,
    #[error("Muitas tentativas sem sucesso. Por segurança, o login está bloqueado por 15 minutos.")]
    LoginBloqueado,
    #[error("Faça login para continuar.")]
    NaoAutenticado,
    #[error("Erro inesperado: {0}")]
    Inesperado(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ErroAnalise {
    #[error("{}", mensagem_sem_analise(*.0))]
    SemCondicoes(MotivoSemAnalise),
    #[error("Já existe uma análise em andamento. Espere terminar para pedir outra.")]
    EmAndamento,
    #[error("Não foi possível analisar seu progresso. Tente novamente.")]
    Falhou,
}

fn mensagem_sem_analise(motivo: MotivoSemAnalise) -> &'static str {
    match motivo {
        MotivoSemAnalise::NotasInsuficientes => "Registre mais notas para analisarmos seu progresso",
        MotivoSemAnalise::SemRoadmapAtivo => "Aceite a primeira fase do seu roadmap para analisar",
        MotivoSemAnalise::SemChaveDeIa => "Configure sua chave de IA para continuar",
    }
}

impl From<ErroRepositorio> for ErroAplicacao {
    fn from(erro: ErroRepositorio) -> Self {
        Self::Inesperado(erro.to_string())
    }
}
