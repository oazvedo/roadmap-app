pub mod casos_de_uso;
mod geracao_unica;
mod geracoes_em_andamento;
mod gerador_com_tentativas;
pub mod leitura;
mod parser;
pub mod politica_tentativas;
pub mod portas;

#[cfg(test)]
mod fake_trilha;
#[cfg(test)]
mod fakes;

pub use geracao_unica::GeracaoUnica;
pub(crate) use geracoes_em_andamento::GeracoesEmAndamento;
pub use gerador_com_tentativas::{DependenciasGerador, GeradorComTentativas, PedidoComTentativas, PromptLlm};
pub(crate) use parser::ler_objeto;
pub use parser::{ErroSaida, interpretar, interpretar_fase};
