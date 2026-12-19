pub mod casos_de_uso;
mod erro_llm;
pub mod portas;

#[cfg(test)]
mod fakes;

pub use erro_llm::ErroLlm;
