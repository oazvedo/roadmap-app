/// Material cifrado da chave de API (envelope encryption, ADR-0003). Só a `infra` sabe produzi-lo e lê-lo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChaveCifrada {
    pub texto_cifrado: Vec<u8>,
    pub iv: Vec<u8>,
    pub tag: Vec<u8>,
    pub dek_cifrada: Vec<u8>,
    pub dek_iv: Vec<u8>,
    pub dek_tag: Vec<u8>,
    pub versao_kek: i32,
}
