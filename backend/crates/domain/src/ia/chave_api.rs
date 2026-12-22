use std::fmt;

use zeroize::Zeroize;

use super::ErroIa;

const TAMANHO_MINIMO: usize = 20;
const TAMANHO_MAXIMO: usize = 512;
const CARACTERES_PARA_PREFIXO: usize = 8;
const CARACTERES_FINAIS_VISIVEIS: usize = 4;
const PONTOS: &str = "••••";

pub struct ChaveApi(String);

impl ChaveApi {
    pub fn new(texto: &str) -> Result<Self, ErroIa> {
        let texto = texto.trim();
        let tamanho = texto.chars().count();
        if tamanho < TAMANHO_MINIMO {
            return Err(ErroIa::ChaveCurta);
        }
        if tamanho > TAMANHO_MAXIMO {
            return Err(ErroIa::ChaveLonga);
        }
        Ok(Self(texto.to_string()))
    }

    pub fn expor(&self) -> &str {
        &self.0
    }

    /// Prefixo até o último hífen dos 8 primeiros caracteres (`sk-ant-`), pontos e os 4 últimos.
    pub fn mascarar(&self) -> ChaveMascarada {
        let caracteres: Vec<char> = self.0.chars().collect();
        let inicio = &caracteres[..CARACTERES_PARA_PREFIXO];
        let prefixo: String = match inicio.iter().rposition(|c| *c == '-') {
            Some(posicao) => inicio[..=posicao].iter().collect(),
            None => String::new(),
        };
        let final_visivel: String = caracteres[caracteres.len() - CARACTERES_FINAIS_VISIVEIS..]
            .iter()
            .collect();

        ChaveMascarada(format!("{prefixo}{PONTOS}{final_visivel}"))
    }
}

impl Drop for ChaveApi {
    fn drop(&mut self) {
        self.0.zeroize();
    }
}

impl fmt::Debug for ChaveApi {
    fn fmt(&self, saida: &mut fmt::Formatter<'_>) -> fmt::Result {
        saida.write_str("ChaveApi(***)")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChaveMascarada(String);

impl ChaveMascarada {
    pub fn restaurar(texto: String) -> Self {
        Self(texto)
    }

    pub fn como_texto(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn mascara_de(texto: &str) -> String {
        ChaveApi::new(texto).unwrap().mascarar().como_texto().to_string()
    }

    #[test]
    fn mascara_chave_da_anthropic() {
        assert_eq!(mascara_de("sk-ant-api03-FALSAabcdefghij7f3a"), "sk-ant-••••7f3a");
    }

    #[test]
    fn mascara_chave_da_openai_com_projeto() {
        assert_eq!(mascara_de("sk-proj-FALSAabcdefghijklmnb21c"), "sk-proj-••••b21c");
    }

    #[test]
    fn mascara_chave_com_prefixo_curto() {
        assert_eq!(mascara_de("xai-FALSAabcdefghijklmnopqrs9d2e"), "xai-••••9d2e");
    }

    #[test]
    fn sem_hifen_no_inicio_nao_mostra_prefixo() {
        assert_eq!(mascara_de("abcdefghijklmnopqrstuvwx1234"), "••••1234");
    }

    #[test]
    fn mascara_nao_contem_o_miolo_da_chave() {
        let mascara = mascara_de("sk-ant-api03-FALSASEGREDOSEGREDO7f3a");

        assert!(!mascara.contains("SEGREDO"));
        assert!(!mascara.contains("api03"));
    }

    #[test]
    fn ignora_espacos_nas_pontas() {
        let chave = ChaveApi::new("  sk-ant-api03-FALSAabcdefghij7f3a\n").unwrap();

        assert_eq!(chave.expor(), "sk-ant-api03-FALSAabcdefghij7f3a");
    }

    #[test]
    fn recusa_chave_curta_e_chave_longa() {
        assert_eq!(ChaveApi::new("sk-curta").unwrap_err(), ErroIa::ChaveCurta);
        assert_eq!(ChaveApi::new(&"a".repeat(513)).unwrap_err(), ErroIa::ChaveLonga);
    }

    #[test]
    fn ca_02_7_debug_nao_mostra_a_chave() {
        let chave = ChaveApi::new("sk-ant-api03-FALSAabcdefghij7f3a").unwrap();

        assert_eq!(format!("{chave:?}"), "ChaveApi(***)");
    }
}
