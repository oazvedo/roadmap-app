pub mod casos_de_uso;
mod geracoes_em_andamento;
pub mod leitura;
mod parser;
pub mod politica_tentativas;
pub mod portas;

#[cfg(test)]
mod fake_trilha;
#[cfg(test)]
mod fakes;

pub use parser::{ErroSaida, interpretar};
