pub mod casos_de_uso;
mod interpretacao;
pub mod leitura;
mod mensagem;
pub mod portas;

pub use interpretacao::interpretar_bloqueios;
pub use mensagem::descrever_material;
