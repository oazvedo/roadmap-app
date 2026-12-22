use std::time::Duration;

use crate::ia::ErroLlm;

pub const DURACAO_MAXIMA_DA_TENTATIVA: Duration = Duration::from_secs(120);
const DURACAO_MAXIMA_TOTAL: Duration = Duration::from_secs(240);
const ESPERA_BASE: Duration = Duration::from_secs(2);
const MAXIMO_DE_REPETICOES: u32 = 2;

/// Se mais uma chamada ao provedor termina dentro do limite da geração (ADR-0011).
pub fn cabe_outra_tentativa(decorrido: Duration, espera: Duration) -> bool {
    decorrido + espera + DURACAO_MAXIMA_DA_TENTATIVA <= DURACAO_MAXIMA_TOTAL
}

#[derive(Default)]
pub struct RepeticoesPorFalha {
    feitas: u32,
}

impl RepeticoesPorFalha {
    /// Quanto esperar antes de repetir; `None` quando é hora de desistir.
    pub fn espera_para_repetir(
        &mut self,
        erro: ErroLlm,
        pedida_pelo_provedor: Option<Duration>,
        decorrido: Duration,
    ) -> Option<Duration> {
        if !matches!(erro, ErroLlm::LimiteRequisicoes | ErroLlm::ProvedorIndisponivel) {
            return None;
        }
        self.feitas += 1;
        let espera = pedida_pelo_provedor.unwrap_or(ESPERA_BASE * self.feitas);
        if self.feitas > MAXIMO_DE_REPETICOES || !cabe_outra_tentativa(decorrido, espera) {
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
        assert!(esperas(ErroLlm::Timeout).is_empty());
        assert!(esperas(ErroLlm::CotaEsgotada).is_empty());
        assert!(esperas(ErroLlm::ChaveInvalida).is_empty());
    }

    #[test]
    fn respeita_o_retry_after_enquanto_couber_no_limite() {
        let erro = ErroLlm::LimiteRequisicoes;
        let mut repeticoes = RepeticoesPorFalha::default();

        let curta = repeticoes.espera_para_repetir(erro, Some(segundos(30)), segundos(90));
        let longa = repeticoes.espera_para_repetir(erro, Some(segundos(31)), segundos(90));

        assert_eq!(curta, Some(segundos(30)));
        assert_eq!(longa, None);
    }
}
