use time::{Duration, OffsetDateTime};

const LIMITE_FALHAS: u8 = 5;
const JANELA: Duration = Duration::minutes(15);
const DURACAO_BLOQUEIO: Duration = Duration::minutes(15);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BloqueioLogin {
    falhas: u8,
    janela_iniciada_em: OffsetDateTime,
    bloqueado_ate: Option<OffsetDateTime>,
}

impl BloqueioLogin {
    pub fn new(agora: OffsetDateTime) -> Self {
        Self::restaurar(0, agora, None)
    }

    pub fn restaurar(
        falhas: u8,
        janela_iniciada_em: OffsetDateTime,
        bloqueado_ate: Option<OffsetDateTime>,
    ) -> Self {
        Self {
            falhas,
            janela_iniciada_em,
            bloqueado_ate,
        }
    }

    pub fn esta_bloqueado(&self, agora: OffsetDateTime) -> bool {
        match self.bloqueado_ate {
            Some(bloqueado_ate) => agora < bloqueado_ate,
            None => false,
        }
    }

    pub fn registrar_falha(&mut self, agora: OffsetDateTime) {
        if self.esta_bloqueado(agora) {
            return;
        }

        let janela_expirou = agora - self.janela_iniciada_em > JANELA;
        if self.falhas == 0 || janela_expirou || self.bloqueado_ate.is_some() {
            *self = Self::new(agora);
        }

        self.falhas += 1;
        if self.falhas >= LIMITE_FALHAS {
            self.bloqueado_ate = Some(agora + DURACAO_BLOQUEIO);
        }
    }

    pub fn falhas(&self) -> u8 {
        self.falhas
    }

    pub fn janela_iniciada_em(&self) -> OffsetDateTime {
        self.janela_iniciada_em
    }

    pub fn bloqueado_ate(&self) -> Option<OffsetDateTime> {
        self.bloqueado_ate
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn com_falhas(quantidade: u8, agora: OffsetDateTime) -> BloqueioLogin {
        let mut bloqueio = BloqueioLogin::new(agora);
        for _ in 0..quantidade {
            bloqueio.registrar_falha(agora);
        }
        bloqueio
    }

    #[test]
    fn ca_01_4_bloqueia_na_quinta_falha_por_15_minutos() {
        let inicio = OffsetDateTime::UNIX_EPOCH;
        assert!(!com_falhas(4, inicio).esta_bloqueado(inicio));

        let bloqueio = com_falhas(5, inicio);
        assert!(bloqueio.esta_bloqueado(inicio + Duration::minutes(14)));
        assert!(!bloqueio.esta_bloqueado(inicio + Duration::minutes(15)));
    }

    #[test]
    fn falha_fora_da_janela_reinicia_a_contagem() {
        let inicio = OffsetDateTime::UNIX_EPOCH;
        let mut bloqueio = com_falhas(4, inicio);
        let depois = inicio + Duration::minutes(16);

        bloqueio.registrar_falha(depois);

        assert_eq!(bloqueio.falhas(), 1);
        assert_eq!(bloqueio.janela_iniciada_em(), depois);
    }

    #[test]
    fn falha_durante_o_bloqueio_nao_prolonga() {
        let inicio = OffsetDateTime::UNIX_EPOCH;
        let mut bloqueio = com_falhas(5, inicio);

        bloqueio.registrar_falha(inicio + Duration::minutes(10));

        assert_eq!(bloqueio.bloqueado_ate(), Some(inicio + DURACAO_BLOQUEIO));
    }

    #[test]
    fn recomeca_quando_o_bloqueio_termina() {
        let inicio = OffsetDateTime::UNIX_EPOCH;
        let mut bloqueio = com_falhas(5, inicio);

        bloqueio.registrar_falha(inicio + DURACAO_BLOQUEIO);

        assert_eq!(bloqueio.falhas(), 1);
        assert_eq!(bloqueio.bloqueado_ate(), None);
    }
}
