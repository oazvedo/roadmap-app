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
