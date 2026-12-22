pub mod casos_de_uso;
pub mod leitura;
mod parser;
pub mod politica_tentativas;
pub mod portas;

#[cfg(test)]
mod fakes;

pub use parser::{ErroSaida, interpretar};
