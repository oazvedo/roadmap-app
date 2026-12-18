use chrono::{DateTime, TimeDelta, Utc};

use super::{HashTokenSessao, PoliticaSessao};
use crate::compartilhado::{SessaoId, UsuarioId};

const INTERVALO_MINIMO_RENOVACAO: TimeDelta = TimeDelta::hours(1);

#[derive(Debug, Clone)]
pub struct Sessao {
    id: SessaoId,
    usuario_id: UsuarioId,
    hash_token: HashTokenSessao,
    criada_em: DateTime<Utc>,
    expira_em: DateTime<Utc>,
}

impl Sessao {
    pub fn new(
        usuario_id: UsuarioId,
        hash_token: HashTokenSessao,
        agora: DateTime<Utc>,
        politica: &PoliticaSessao,
    ) -> Self {
        Self::restaurar(
            SessaoId::new(),
            usuario_id,
            hash_token,
            agora,
            politica.vencimento(agora, agora),
        )
    }

    pub fn restaurar(
        id: SessaoId,
        usuario_id: UsuarioId,
        hash_token: HashTokenSessao,
        criada_em: DateTime<Utc>,
        expira_em: DateTime<Utc>,
    ) -> Self {
        Self {
            id,
            usuario_id,
            hash_token,
            criada_em,
            expira_em,
        }
    }

    pub fn esta_valida(&self, agora: DateTime<Utc>) -> bool {
        agora < self.expira_em
    }

    pub fn precisa_renovar(&self, agora: DateTime<Utc>, politica: &PoliticaSessao) -> bool {
        let ganho = politica.vencimento(self.criada_em, agora) - self.expira_em;
        self.esta_valida(agora) && ganho > INTERVALO_MINIMO_RENOVACAO
    }

    pub fn renovar(&mut self, agora: DateTime<Utc>, politica: &PoliticaSessao) {
        if self.precisa_renovar(agora, politica) {
            self.expira_em = politica.vencimento(self.criada_em, agora);
        }
    }

    pub fn id(&self) -> SessaoId {
        self.id
    }

    pub fn usuario_id(&self) -> UsuarioId {
        self.usuario_id
    }

    pub fn hash_token(&self) -> HashTokenSessao {
        self.hash_token
    }

    pub fn criada_em(&self) -> DateTime<Utc> {
        self.criada_em
    }

    pub fn expira_em(&self) -> DateTime<Utc> {
        self.expira_em
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn politica() -> PoliticaSessao {
        PoliticaSessao::new(TimeDelta::hours(24), TimeDelta::days(30))
    }

    fn nova_sessao(agora: DateTime<Utc>) -> Sessao {
        let hash = HashTokenSessao::new([7; 32]);
        Sessao::new(UsuarioId::new(), hash, agora, &politica())
    }

    #[test]
    fn vence_24_horas_depois() {
        let inicio = DateTime::UNIX_EPOCH;
        let sessao = nova_sessao(inicio);

        assert!(sessao.esta_valida(inicio + TimeDelta::hours(23)));
        assert!(!sessao.esta_valida(inicio + TimeDelta::hours(24)));
    }

    #[test]
    fn ca_rf01_11_renova_so_depois_de_1_hora() {
        let inicio = DateTime::UNIX_EPOCH;
        let mut sessao = nova_sessao(inicio);
        assert!(!sessao.precisa_renovar(inicio + TimeDelta::hours(1), &politica()));

        let depois = inicio + TimeDelta::minutes(61);
        assert!(sessao.precisa_renovar(depois, &politica()));
        sessao.renovar(depois, &politica());

        assert_eq!(sessao.expira_em(), depois + TimeDelta::hours(24));
    }

    #[test]
    fn ca_rf01_11_nao_passa_de_30_dias() {
        let inicio = DateTime::UNIX_EPOCH;
        let limite = inicio + TimeDelta::days(30);
        let hash = HashTokenSessao::new([7; 32]);
        let agora = limite - TimeDelta::hours(2);
        let mut sessao = Sessao::restaurar(
            SessaoId::new(),
            UsuarioId::new(),
            hash,
            inicio,
            agora + TimeDelta::minutes(30),
        );

        sessao.renovar(agora, &politica());
        assert_eq!(sessao.expira_em(), limite);
        assert!(!sessao.precisa_renovar(limite - TimeDelta::minutes(1), &politica()));
        assert!(!sessao.esta_valida(limite));
    }

    #[test]
    fn sessao_vencida_nao_volta_a_valer() {
        let inicio = DateTime::UNIX_EPOCH;
        let mut sessao = nova_sessao(inicio);
        let depois = inicio + TimeDelta::hours(25);

        sessao.renovar(depois, &politica());

        assert!(!sessao.esta_valida(depois));
    }
}
