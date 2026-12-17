use std::sync::Arc;

use crate::saude::portas::VerificadorBanco;

pub struct SaidaSaude {
    pub banco_disponivel: bool,
}

/// Informa se a API e suas dependências estão funcionando (plano M1, CA-M1.2 e CA-M1.3).
pub struct VerificarSaude {
    verificador_banco: Arc<dyn VerificadorBanco>,
}

impl VerificarSaude {
    pub fn new(verificador_banco: Arc<dyn VerificadorBanco>) -> Self {
        Self { verificador_banco }
    }

    pub async fn executar(&self) -> SaidaSaude {
        let banco_disponivel = self.verificador_banco.esta_disponivel().await;
        SaidaSaude { banco_disponivel }
    }
}

#[cfg(test)]
mod testes {
    use async_trait::async_trait;

    use super::*;

    struct VerificadorBancoFake {
        disponivel: bool,
    }

    #[async_trait]
    impl VerificadorBanco for VerificadorBancoFake {
        async fn esta_disponivel(&self) -> bool {
            self.disponivel
        }
    }

    fn criar_caso_de_uso(banco_disponivel: bool) -> VerificarSaude {
        let verificador = VerificadorBancoFake {
            disponivel: banco_disponivel,
        };
        VerificarSaude::new(Arc::new(verificador))
    }

    #[tokio::test]
    async fn informa_banco_disponivel_quando_o_banco_responde() {
        let caso_de_uso = criar_caso_de_uso(true);

        let saida = caso_de_uso.executar().await;

        assert!(saida.banco_disponivel);
    }

    #[tokio::test]
    async fn informa_banco_indisponivel_quando_o_banco_nao_responde() {
        let caso_de_uso = criar_caso_de_uso(false);

        let saida = caso_de_uso.executar().await;

        assert!(!saida.banco_disponivel);
    }
}
