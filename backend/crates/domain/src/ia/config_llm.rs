use time::OffsetDateTime;
use uuid::Uuid;

use super::{ChaveApi, ChaveMascarada, ErroIa, ProvedorLlm, StatusConfigLlm, UrlBaseLlm};
use crate::compartilhado::UsuarioId;

const TAMANHO_MAXIMO_MODELO: usize = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ConfigLlmId(Uuid);

impl ConfigLlmId {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }

    pub fn para_uuid(self) -> Uuid {
        self.0
    }
}

impl From<Uuid> for ConfigLlmId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

pub struct EntradaConfigLlm<'a> {
    pub usuario_id: UsuarioId,
    pub provedor: ProvedorLlm,
    pub modelo: Option<&'a str>,
    pub url_base: Option<&'a str>,
}

pub struct DadosConfigLlm {
    pub id: ConfigLlmId,
    pub usuario_id: UsuarioId,
    pub provedor: ProvedorLlm,
    pub modelo: Option<String>,
    pub url_base: Option<UrlBaseLlm>,
    pub chave_mascarada: ChaveMascarada,
    pub status: StatusConfigLlm,
    pub testada_em: Option<OffsetDateTime>,
    pub criada_em: OffsetDateTime,
}

#[derive(Debug, Clone)]
pub struct ConfigLlm {
    id: ConfigLlmId,
    usuario_id: UsuarioId,
    provedor: ProvedorLlm,
    modelo: Option<String>,
    url_base: Option<UrlBaseLlm>,
    chave_mascarada: ChaveMascarada,
    status: StatusConfigLlm,
    testada_em: Option<OffsetDateTime>,
    criada_em: OffsetDateTime,
}

impl ConfigLlm {
    /// Valida os campos informados pela pessoa e monta a configuração com a chave já mascarada.
    pub fn nova(entrada: EntradaConfigLlm, chave: &ChaveApi, agora: OffsetDateTime) -> Result<Self, ErroIa> {
        Ok(Self::restaurar(DadosConfigLlm {
            id: ConfigLlmId::new(),
            usuario_id: entrada.usuario_id,
            provedor: entrada.provedor,
            modelo: validar_modelo(entrada.modelo)?,
            url_base: validar_url_base(entrada.provedor, entrada.url_base)?,
            chave_mascarada: chave.mascarar(),
            status: StatusConfigLlm::Unverified,
            testada_em: None,
            criada_em: agora,
        }))
    }

    pub fn restaurar(dados: DadosConfigLlm) -> Self {
        Self {
            id: dados.id,
            usuario_id: dados.usuario_id,
            provedor: dados.provedor,
            modelo: dados.modelo,
            url_base: dados.url_base,
            chave_mascarada: dados.chave_mascarada,
            status: dados.status,
            testada_em: dados.testada_em,
            criada_em: dados.criada_em,
        }
    }

    pub fn marcar_testada(&mut self, status: StatusConfigLlm, agora: OffsetDateTime) {
        self.status = status;
        self.testada_em = Some(agora);
    }

    pub fn id(&self) -> ConfigLlmId {
        self.id
    }

    pub fn usuario_id(&self) -> UsuarioId {
        self.usuario_id
    }

    pub fn provedor(&self) -> ProvedorLlm {
        self.provedor
    }

    pub fn modelo(&self) -> Option<&str> {
        self.modelo.as_deref()
    }

    pub fn url_base(&self) -> Option<&UrlBaseLlm> {
        self.url_base.as_ref()
    }

    pub fn chave_mascarada(&self) -> &ChaveMascarada {
        &self.chave_mascarada
    }

    pub fn status(&self) -> StatusConfigLlm {
        self.status
    }

    pub fn testada_em(&self) -> Option<OffsetDateTime> {
        self.testada_em
    }

    pub fn criada_em(&self) -> OffsetDateTime {
        self.criada_em
    }
}

fn validar_modelo(modelo: Option<&str>) -> Result<Option<String>, ErroIa> {
    let Some(modelo) = modelo.map(str::trim).filter(|texto| !texto.is_empty()) else {
        return Ok(None);
    };
    if modelo.chars().count() > TAMANHO_MAXIMO_MODELO {
        return Err(ErroIa::ModeloLongo);
    }
    Ok(Some(modelo.to_string()))
}

fn validar_url_base(provedor: ProvedorLlm, url_base: Option<&str>) -> Result<Option<UrlBaseLlm>, ErroIa> {
    let informada = url_base.map(str::trim).filter(|texto| !texto.is_empty());
    match (provedor, informada) {
        (ProvedorLlm::OpenaiCompatible, Some(url)) => Ok(Some(UrlBaseLlm::new(url)?)),
        (ProvedorLlm::OpenaiCompatible, None) => Err(ErroIa::UrlBaseObrigatoria),
        (_, Some(_)) => Err(ErroIa::UrlBaseNaoPermitida),
        (_, None) => Ok(None),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn chave() -> ChaveApi {
        ChaveApi::new("sk-ant-api03-FALSAabcdefghij7f3a").unwrap()
    }

    fn criar(provedor: ProvedorLlm, modelo: Option<&str>, url: Option<&str>) -> Result<ConfigLlm, ErroIa> {
        let entrada = EntradaConfigLlm {
            usuario_id: UsuarioId::new(),
            provedor,
            modelo,
            url_base: url,
        };
        ConfigLlm::nova(entrada, &chave(), OffsetDateTime::UNIX_EPOCH)
    }

    #[test]
    fn nasce_nao_verificada_e_com_a_chave_mascarada() {
        let config = criar(ProvedorLlm::Anthropic, None, None).unwrap();

        assert_eq!(config.status(), StatusConfigLlm::Unverified);
        assert_eq!(config.testada_em(), None);
        assert_eq!(config.chave_mascarada().como_texto(), "sk-ant-••••7f3a");
    }

    #[test]
    fn openai_compativel_exige_url_base() {
        let sem_url = criar(ProvedorLlm::OpenaiCompatible, None, None);
        let com_url = criar(
            ProvedorLlm::OpenaiCompatible,
            None,
            Some("https://gateway.exemplo.com/v1"),
        );

        assert_eq!(sem_url.unwrap_err(), ErroIa::UrlBaseObrigatoria);
        assert!(com_url.unwrap().url_base().is_some());
    }

    #[test]
    fn outros_provedores_nao_aceitam_url_base() {
        let config = criar(ProvedorLlm::Openai, None, Some("https://gateway.exemplo.com"));

        assert_eq!(config.unwrap_err(), ErroIa::UrlBaseNaoPermitida);
    }

    #[test]
    fn campo_em_branco_conta_como_nao_informado() {
        let config = criar(ProvedorLlm::Xai, Some("   "), Some("")).unwrap();

        assert_eq!(config.modelo(), None);
        assert!(config.url_base().is_none());
    }

    #[test]
    fn limita_o_nome_do_modelo() {
        let longo = "m".repeat(101);

        assert_eq!(
            criar(ProvedorLlm::Xai, Some(&longo), None).unwrap_err(),
            ErroIa::ModeloLongo
        );
    }

    #[test]
    fn marcar_testada_guarda_status_e_data() {
        let mut config = criar(ProvedorLlm::Anthropic, None, None).unwrap();
        let agora = OffsetDateTime::UNIX_EPOCH + time::Duration::hours(1);

        config.marcar_testada(StatusConfigLlm::Valid, agora);

        assert_eq!(config.status(), StatusConfigLlm::Valid);
        assert_eq!(config.testada_em(), Some(agora));
    }
}
