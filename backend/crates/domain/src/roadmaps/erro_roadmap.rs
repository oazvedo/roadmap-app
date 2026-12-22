/// O que a pessoa informou errado; a mensagem vai para a tela.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ErroPedidoRoadmap {
    #[error("Informe o seu cargo atual, com até 120 caracteres.")]
    CargoAtualInvalido,
    #[error("Informe o cargo-alvo")]
    CargoAlvoVazio,
    #[error("O cargo-alvo deve ter de 3 a 120 caracteres.")]
    CargoAlvoInvalido,
    #[error("Os anos de experiência vão de 0 a 50.")]
    ExperienciaInvalida,
    #[error("Informe até 20 itens de stack, com até 120 caracteres cada.")]
    StackInvalida,
    #[error("As horas por semana vão de 1 a 60.")]
    HorasInvalidas,
    #[error("O prazo deve ser uma data futura.")]
    PrazoInvalido,
    #[error("Os objetivos podem ter até 2.000 caracteres.")]
    ObjetivosLongos,
}

/// O que a IA devolveu fora das regras; a mensagem volta para ela na nova tentativa (RNF-13).
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ErroConteudoRoadmap {
    #[error("o roadmap deve ter de 3 a 8 fases")]
    QuantidadeDeFases,
    #[error("fase {fase}: {campo} vazio ou longo demais")]
    Texto { fase: usize, campo: &'static str },
    #[error("fase {fase}: quantidade de {campo} fora do limite")]
    Quantidade { fase: usize, campo: &'static str },
    #[error("fase {fase}: falta pelo menos uma skill comportamental (soft)")]
    SemSkillComportamental { fase: usize },
    #[error("fase {fase}: há skills com o mesmo nome")]
    SkillRepetida { fase: usize },
    #[error("fase {fase}: skill ligada a uma tarefa que não existe")]
    TarefaInexistente { fase: usize },
    #[error("fase {fase}: a mesma tarefa ou skill aparece mais de uma vez")]
    ItemRepetido { fase: usize },
}

/// Mudança que o andamento do roadmap não permite (RF-04); a mensagem vai para a tela.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ErroTrilha {
    #[error("Fase não encontrada.")]
    FaseNaoEncontrada,
    #[error("Tarefa não encontrada.")]
    TarefaNaoEncontrada,
    #[error("Aceite a fase anterior primeiro")]
    FaseAnteriorNaoAceita,
    #[error("O status atual da fase não permite essa mudança.")]
    StatusNaoPermite,
    #[error("Conclua ou dispense as tarefas obrigatórias primeiro.")]
    TarefasObrigatoriasAbertas,
    #[error("Envie todas as fases ainda não aceitas, uma vez cada.")]
    OrdemInvalida,
    #[error("Este roadmap já foi encerrado.")]
    RoadmapEncerrado,
}
