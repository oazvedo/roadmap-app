use std::time::Duration;

use crate::ia::ErroLlm;

pub const DURACAO_MAXIMA_DA_TENTATIVA: Duration = Duration::from_secs(45);
const DURACAO_MAXIMA_TOTAL: Duration = Duration::from_secs(120);
const ESPERA_BASE: Duration = Duration::from_secs(2);

/// Se mais uma chamada ao provedor termina dentro do limite da geração (ADR-0011).
pub fn cabe_outra_tentativa(decorrido: Duration, espera: Duration) -> bool {
    decorrido + espera + DURACAO_MAXIMA_DA_TENTATIVA <= DURACAO_MAXIMA_TOTAL
}

#[derive(Default)]
pub struct RepeticoesPorFalha {
    por_timeout: u32,
    por_provedor: u32,
}

impl RepeticoesPorFalha {
    /// Quanto esperar antes de repetir; `None` quando é hora de desistir.
    pub fn espera_para_repetir(
        &mut self,
        erro: ErroLlm,
        pedida_pelo_provedor: Option<Duration>,
        decorrido: Duration,
    ) -> Option<Duration> {
        let (feitas, maximo) = match erro {
            ErroLlm::Timeout => (&mut self.por_timeout, 1),
            ErroLlm::LimiteRequisicoes | ErroLlm::ProvedorIndisponivel => (&mut self.por_provedor, 2),
            ErroLlm::ChaveInvalida | ErroLlm::CotaEsgotada | ErroLlm::DestinoNaoPermitido => return None,
        };
        *feitas += 1;
        let espera = pedida_pelo_provedor.unwrap_or(ESPERA_BASE * *feitas);
        if *feitas > maximo || !cabe_outra_tentativa(decorrido, espera) {
            return None;
        }
        Some(espera)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn segundos(quantidade: u64) -> Duration {
        Duration::from_secs(quantidade)
    }

    fn esperas(erro: ErroLlm) -> Vec<u64> {
        let mut repeticoes = RepeticoesPorFalha::default();
        let mut esperas = Vec::new();
        while let Some(espera) = repeticoes.espera_para_repetir(erro, None, Duration::ZERO) {
            esperas.push(espera.as_secs());
        }
        esperas
    }

    #[test]
    fn cada_falha_tem_o_seu_numero_de_repeticoes() {
        assert_eq!(esperas(ErroLlm::LimiteRequisicoes), [2, 4]);
        assert_eq!(esperas(ErroLlm::ProvedorIndisponivel), [2, 4]);
        assert_eq!(esperas(ErroLlm::Timeout), [2]);
        assert!(esperas(ErroLlm::CotaEsgotada).is_empty());
        assert!(esperas(ErroLlm::ChaveInvalida).is_empty());
    }

    #[test]
    fn respeita_o_retry_after_enquanto_couber_em_dois_minutos() {
        let erro = ErroLlm::LimiteRequisicoes;
        let mut repeticoes = RepeticoesPorFalha::default();

        let curta = repeticoes.espera_para_repetir(erro, Some(segundos(30)), segundos(45));
        let longa = repeticoes.espera_para_repetir(erro, Some(segundos(31)), segundos(45));

        assert_eq!(curta, Some(segundos(30)));
        assert_eq!(longa, None);
    }
}
