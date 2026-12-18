use chrono::{DateTime, TimeDelta, Utc};

#[derive(Debug, Clone, Copy)]
pub struct PoliticaSessao {
    validade: TimeDelta,
    limite_absoluto: TimeDelta,
}

impl PoliticaSessao {
    pub fn new(validade: TimeDelta, limite_absoluto: TimeDelta) -> Self {
        Self {
            validade,
            limite_absoluto,
        }
    }

    pub fn vencimento(&self, criada_em: DateTime<Utc>, agora: DateTime<Utc>) -> DateTime<Utc> {
        (agora + self.validade).min(criada_em + self.limite_absoluto)
    }
}
