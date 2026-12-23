const TAMANHO_DO_TRECHO: usize = 160;

/// O começo da própria nota: nada escrito pela IA é mostrado como evidência.
pub fn trecho_da_nota(conteudo: &str) -> String {
    let mut caracteres = conteudo.chars();
    let mut trecho: String = caracteres.by_ref().take(TAMANHO_DO_TRECHO).collect();
    if caracteres.next().is_some() {
        trecho.truncate(trecho.trim_end().len());
        trecho.push('…');
    }
    trecho
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn a_nota_curta_vai_inteira() {
        let nota = "ã".repeat(TAMANHO_DO_TRECHO);

        assert_eq!(trecho_da_nota(&nota), nota);
    }

    #[test]
    fn a_nota_longa_e_cortada_por_caractere_e_ganha_reticencias() {
        let comeco = "ç".repeat(TAMANHO_DO_TRECHO - 1);
        let nota = format!("{comeco} resto");

        assert_eq!(trecho_da_nota(&nota), format!("{comeco}…"));
    }
}
