use super::ErroAplicacao;

const MAXIMO_POR_PAGINA: u32 = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RequisicaoPagina {
    pagina: u32,
    tamanho: u32,
}

impl RequisicaoPagina {
    pub fn new(pagina: u32, tamanho: u32) -> Result<Self, ErroAplicacao> {
        if pagina == 0 || !(1..=MAXIMO_POR_PAGINA).contains(&tamanho) {
            return Err(ErroAplicacao::PaginacaoInvalida);
        }
        Ok(Self { pagina, tamanho })
    }

    /// Para a consulta que só pode achar um item.
    pub fn primeiro() -> Self {
        Self {
            pagina: 1,
            tamanho: 1,
        }
    }

    pub fn pagina(self) -> u32 {
        self.pagina
    }

    pub fn tamanho(self) -> u32 {
        self.tamanho
    }

    pub fn deslocamento(self) -> i64 {
        i64::from(self.pagina - 1) * i64::from(self.tamanho)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResultadoPaginado<T> {
    pub itens: Vec<T>,
    pub requisicao: RequisicaoPagina,
    pub total_de_itens: u64,
}

impl<T> ResultadoPaginado<T> {
    pub fn total_de_paginas(&self) -> u64 {
        self.total_de_itens.div_ceil(u64::from(self.requisicao.tamanho))
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn recusa_pagina_zero_e_tamanho_fora_do_limite() {
        for (pagina, tamanho) in [(0, 20), (1, 0), (1, 101)] {
            let resultado = RequisicaoPagina::new(pagina, tamanho);
            assert_eq!(resultado, Err(ErroAplicacao::PaginacaoInvalida));
        }
        assert!(RequisicaoPagina::new(1, 100).is_ok());
    }

    #[test]
    fn calcula_deslocamento_e_total_de_paginas() {
        let requisicao = RequisicaoPagina::new(3, 20).unwrap();
        assert_eq!(requisicao.deslocamento(), 40);

        for (total_de_itens, paginas) in [(0, 0), (20, 1), (21, 2), (135, 7)] {
            let resultado = ResultadoPaginado::<()> {
                itens: Vec::new(),
                requisicao,
                total_de_itens,
            };
            assert_eq!(resultado.total_de_paginas(), paginas);
        }
    }
}
