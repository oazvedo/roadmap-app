mod destino_seguro;
mod ip_publico;
mod mapeamento_erros;

pub use destino_seguro::{DestinoSeguro, validar_destino};
pub use ip_publico::ip_publico;
pub use mapeamento_erros::classificar_resposta;
