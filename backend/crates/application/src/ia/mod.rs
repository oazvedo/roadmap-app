pub mod casos_de_uso;
mod erro_llm;
pub mod portas;

#[cfg(test)]
pub(crate) mod fakes;

pub use erro_llm::ErroLlm;
