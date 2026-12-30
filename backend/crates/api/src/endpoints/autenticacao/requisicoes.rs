use application::autenticacao::casos_de_uso::{EntradaCadastrar, EntradaEntrar};
use serde::Deserialize;
use utoipa::ToSchema;

// Sem Debug de propósito: os dois corpos carregam a senha.
#[derive(Deserialize, ToSchema)]
pub struct RequisicaoCadastro {
    email: String,
    password: String,
    #[serde(rename = "acceptPrivacy", default)]
    aceitou_privacidade: bool,
}

#[derive(Deserialize, ToSchema)]
pub struct RequisicaoLogin {
    email: String,
    password: String,
}

impl From<RequisicaoCadastro> for EntradaCadastrar {
    fn from(requisicao: RequisicaoCadastro) -> Self {
        Self {
            email: requisicao.email,
            senha: requisicao.password,
            aceitou_privacidade: requisicao.aceitou_privacidade,
        }
    }
}

impl From<RequisicaoLogin> for EntradaEntrar {
    fn from(requisicao: RequisicaoLogin) -> Self {
        Self {
            email: requisicao.email,
            senha: requisicao.password,
        }
    }
}
