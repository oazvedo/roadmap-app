use application::ia::ErroLlm;

const PALAVRAS_DE_COTA: [&str; 3] = ["quota", "credit", "billing"];
/// A xAI responde 400, e não 401, para uma chave errada.
const RECUSA_DE_CHAVE: &str = "incorrect api key";

/// `None` quando a resposta é de sucesso. Nunca olha nem devolve o texto do provedor além de procurar as palavras de cota e de chave recusada.
pub fn classificar_resposta(status: u16, corpo: &str) -> Option<ErroLlm> {
    if (200..300).contains(&status) {
        return None;
    }
    let corpo = corpo.to_lowercase();
    let fala_de_cota = PALAVRAS_DE_COTA.iter().any(|palavra| corpo.contains(palavra));

    Some(match status {
        401 | 403 => ErroLlm::ChaveInvalida,
        402 => ErroLlm::CotaEsgotada,
        429 if fala_de_cota => ErroLlm::CotaEsgotada,
        429 => ErroLlm::LimiteRequisicoes,
        400 if corpo.contains(RECUSA_DE_CHAVE) => ErroLlm::ChaveInvalida,
        400 if fala_de_cota => ErroLlm::CotaEsgotada,
        _ => ErroLlm::ProvedorIndisponivel,
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn sucesso_nao_e_erro() {
        assert_eq!(classificar_resposta(200, ""), None);
        assert_eq!(classificar_resposta(204, ""), None);
    }

    #[test]
    fn chave_recusada() {
        assert_eq!(classificar_resposta(401, ""), Some(ErroLlm::ChaveInvalida));
        assert_eq!(classificar_resposta(403, "{}"), Some(ErroLlm::ChaveInvalida));
    }

    #[test]
    fn ca_02_3_limite_de_requisicoes_e_cota_sao_erros_diferentes() {
        let limite = classificar_resposta(429, r#"{"error":{"type":"rate_limit_error"}}"#);
        let cota = classificar_resposta(429, r#"{"error":{"code":"insufficient_quota"}}"#);

        assert_eq!(limite, Some(ErroLlm::LimiteRequisicoes));
        assert_eq!(cota, Some(ErroLlm::CotaEsgotada));
    }

    #[test]
    fn pagamento_necessario_e_saldo_baixo_sao_cota() {
        assert_eq!(classificar_resposta(402, ""), Some(ErroLlm::CotaEsgotada));
        let saldo = classificar_resposta(400, "Your credit balance is too low to access the API");
        assert_eq!(saldo, Some(ErroLlm::CotaEsgotada));
    }

    #[test]
    fn erro_nao_reconhecido_vira_provedor_indisponivel() {
        for status in [400, 404, 418, 500, 502, 503] {
            assert_eq!(
                classificar_resposta(status, "outra coisa"),
                Some(ErroLlm::ProvedorIndisponivel),
                "{status}"
            );
        }
    }

    #[test]
    fn chave_recusada_pela_xai_com_400_e_chave_invalida() {
        let corpo = r#"{"code":"invalid-argument","error":"Incorrect API key provided. You can obtain an API key from https://console.x.ai."}"#;

        assert_eq!(classificar_resposta(400, corpo), Some(ErroLlm::ChaveInvalida));
    }
}
