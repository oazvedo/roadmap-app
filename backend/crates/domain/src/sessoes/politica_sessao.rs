use time::{Duration, OffsetDateTime};

#[derive(Debug, Clone, Copy)]
pub struct PoliticaSessao {
    validade: Duration,
    limite_absoluto: Duration,
}

impl PoliticaSessao {
    pub fn new(validade: Duration, limite_absoluto: Duration) -> Self {
        Self {
            validade,
            limite_absoluto,
        }
    }

    pub fn vencimento(&self, criada_em: OffsetDateTime, agora: OffsetDateTime) -> OffsetDateTime {
        (agora + self.validade).min(criada_em + self.limite_absoluto)
    }
}
