/// Devolve o texto sem espaços nas pontas, se couber no limite e não ficar vazio.
pub(super) fn limpar(texto: &str, maximo: usize) -> Option<String> {
    let texto = texto.trim();
    if texto.is_empty() || texto.chars().count() > maximo {
        return None;
    }
    Some(texto.to_string())
}
