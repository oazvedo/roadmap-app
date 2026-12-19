use std::sync::Arc;

use domain::compartilhado::UsuarioId;
use domain::ia::{ChaveApi, ConfigLlm, EntradaConfigLlm, ProvedorLlm, StatusConfigLlm};

use crate::compartilhado::{ErroAplicacao, Relogio};
use crate::ia::portas::{CifradorChave, RepositorioConfigsLlm, TestadorChaveLlm};

pub struct EntradaSalvarConfigLlm {
    pub usuario_id: UsuarioId,
    pub provedor: String,
    pub modelo: Option<String>,
    pub url_base: Option<String>,
    pub chave: String,
    pub salvar_mesmo_sem_verificar: bool,
}

pub struct SalvarConfigLlm {
    repositorio: Arc<dyn RepositorioConfigsLlm>,
    cifrador: Arc<dyn CifradorChave>,
    testador: Arc<dyn TestadorChaveLlm>,
    relogio: Arc<dyn Relogio>,
}

impl SalvarConfigLlm {
    pub fn new(
        repositorio: Arc<dyn RepositorioConfigsLlm>,
        cifrador: Arc<dyn CifradorChave>,
        testador: Arc<dyn TestadorChaveLlm>,
        relogio: Arc<dyn Relogio>,
    ) -> Self {
        Self {
            repositorio,
            cifrador,
            testador,
            relogio,
        }
    }

    pub async fn executar(&self, entrada: EntradaSalvarConfigLlm) -> Result<ConfigLlm, ErroAplicacao> {
        let provedor = ProvedorLlm::de_texto(&entrada.provedor)?;
        let chave = ChaveApi::new(&entrada.chave)?;
        let dados = EntradaConfigLlm {
            usuario_id: entrada.usuario_id,
            provedor,
            modelo: entrada.modelo.as_deref(),
            url_base: entrada.url_base.as_deref(),
        };
        let agora = self.relogio.agora();
        let mut config = ConfigLlm::nova(dados, &chave, agora)?;

        let status = self
            .testar(&config, &chave, entrada.salvar_mesmo_sem_verificar)
            .await?;
        config.marcar_testada(status, agora);

        let cifrada = self.cifrador.cifrar(&chave, entrada.usuario_id, provedor)?;
        self.repositorio.salvar(&config, &cifrada).await?;
        Ok(config)
    }

    async fn testar(
        &self,
        config: &ConfigLlm,
        chave: &ChaveApi,
        salvar_mesmo_sem_verificar: bool,
    ) -> Result<StatusConfigLlm, ErroAplicacao> {
        let resultado = self
            .testador
            .testar(config.provedor(), config.url_base(), chave)
            .await;

        match resultado {
            Ok(()) => Ok(StatusConfigLlm::Valid),
            Err(erro) if erro.permite_salvar_mesmo_assim() && salvar_mesmo_sem_verificar => {
                Ok(StatusConfigLlm::Unverified)
            }
            Err(erro) => Err(ErroAplicacao::TesteChaveFalhou(erro)),
        }
    }
}

#[cfg(test)]
mod testes {
    use domain::ia::ErroIa;

    use super::*;
    use crate::ia::ErroLlm;
    use crate::ia::fakes::{BancoIa, CHAVE_NOVA, CHAVE_VALIDA};

    fn caso_de_uso(banco: &Arc<BancoIa>) -> SalvarConfigLlm {
        SalvarConfigLlm::new(banco.clone(), banco.clone(), banco.clone(), banco.clone())
    }

    fn entrada(usuario_id: UsuarioId, chave: &str) -> EntradaSalvarConfigLlm {
        EntradaSalvarConfigLlm {
            usuario_id,
            provedor: "anthropic".to_string(),
            modelo: None,
            url_base: None,
            chave: chave.to_string(),
            salvar_mesmo_sem_verificar: false,
        }
    }

    #[tokio::test]
    async fn ca_02_1_chave_valida_e_testada_e_salva_cifrada() {
        let banco = Arc::new(BancoIa::default());

        let config = caso_de_uso(&banco)
            .executar(entrada(UsuarioId::new(), CHAVE_VALIDA))
            .await
            .unwrap();

        assert_eq!(config.status(), StatusConfigLlm::Valid);
        assert_eq!(config.chave_mascarada().como_texto(), "sk-ant-••••7f3a");
        assert_eq!(*banco.testes.lock().unwrap(), vec!["anthropic".to_string()]);
        let configs = banco.configs.lock().unwrap();
        assert_eq!(configs.len(), 1);
        assert_ne!(configs[0].1.texto_cifrado, CHAVE_VALIDA.as_bytes());
    }

    #[tokio::test]
    async fn ca_02_2_chave_invalida_nao_e_salva_nem_com_confirmacao() {
        let banco = Arc::new(BancoIa::default());
        banco.falhar_teste_com(ErroLlm::ChaveInvalida);
        let mut dados = entrada(UsuarioId::new(), CHAVE_VALIDA);
        dados.salvar_mesmo_sem_verificar = true;

        let resultado = caso_de_uso(&banco).executar(dados).await;

        assert_eq!(
            resultado.unwrap_err(),
            ErroAplicacao::TesteChaveFalhou(ErroLlm::ChaveInvalida)
        );
        assert_eq!(banco.quantidade_de_configs(), 0);
    }

    #[tokio::test]
    async fn destino_nao_permitido_nao_e_salvo_nem_com_confirmacao() {
        let banco = Arc::new(BancoIa::default());
        banco.falhar_teste_com(ErroLlm::DestinoNaoPermitido);
        let mut dados = entrada(UsuarioId::new(), CHAVE_VALIDA);
        dados.salvar_mesmo_sem_verificar = true;

        let resultado = caso_de_uso(&banco).executar(dados).await;

        assert_eq!(
            resultado.unwrap_err(),
            ErroAplicacao::TesteChaveFalhou(ErroLlm::DestinoNaoPermitido)
        );
        assert_eq!(banco.quantidade_de_configs(), 0);
    }

    #[tokio::test]
    async fn ca_02_3_falha_temporaria_nao_salva_sem_confirmacao() {
        for erro in [
            ErroLlm::LimiteRequisicoes,
            ErroLlm::CotaEsgotada,
            ErroLlm::Timeout,
            ErroLlm::ProvedorIndisponivel,
        ] {
            let banco = Arc::new(BancoIa::default());
            banco.falhar_teste_com(erro);

            let resultado = caso_de_uso(&banco)
                .executar(entrada(UsuarioId::new(), CHAVE_VALIDA))
                .await;

            assert_eq!(resultado.unwrap_err(), ErroAplicacao::TesteChaveFalhou(erro));
            assert_eq!(banco.quantidade_de_configs(), 0);
        }
    }

    #[tokio::test]
    async fn falha_temporaria_confirmada_salva_como_nao_verificada() {
        let banco = Arc::new(BancoIa::default());
        banco.falhar_teste_com(ErroLlm::Timeout);
        let mut dados = entrada(UsuarioId::new(), CHAVE_VALIDA);
        dados.salvar_mesmo_sem_verificar = true;

        let config = caso_de_uso(&banco).executar(dados).await.unwrap();

        assert_eq!(config.status(), StatusConfigLlm::Unverified);
        assert_eq!(banco.quantidade_de_configs(), 1);
    }

    #[tokio::test]
    async fn ca_02_5_rotacao_substitui_a_chave_antiga() {
        let banco = Arc::new(BancoIa::default());
        let usuario_id = UsuarioId::new();
        let caso = caso_de_uso(&banco);
        caso.executar(entrada(usuario_id, CHAVE_VALIDA)).await.unwrap();

        let config = caso.executar(entrada(usuario_id, CHAVE_NOVA)).await.unwrap();

        assert_eq!(config.chave_mascarada().como_texto(), "sk-ant-••••b21c");
        let configs = banco.configs.lock().unwrap();
        assert_eq!(configs.len(), 1);
        assert_ne!(
            configs[0].1.texto_cifrado,
            CHAVE_VALIDA.as_bytes().iter().rev().copied().collect::<Vec<u8>>()
        );
    }

    #[tokio::test]
    async fn ca_rf02_6_salvar_duas_vezes_deixa_uma_configuracao() {
        let banco = Arc::new(BancoIa::default());
        let usuario_id = UsuarioId::new();
        let caso = caso_de_uso(&banco);

        caso.executar(entrada(usuario_id, CHAVE_VALIDA)).await.unwrap();
        caso.executar(entrada(usuario_id, CHAVE_VALIDA)).await.unwrap();

        assert_eq!(banco.quantidade_de_configs(), 1);
    }

    #[tokio::test]
    async fn pessoas_diferentes_tem_configuracoes_separadas() {
        let banco = Arc::new(BancoIa::default());
        let caso = caso_de_uso(&banco);

        caso.executar(entrada(UsuarioId::new(), CHAVE_VALIDA))
            .await
            .unwrap();
        caso.executar(entrada(UsuarioId::new(), CHAVE_NOVA))
            .await
            .unwrap();

        assert_eq!(banco.quantidade_de_configs(), 2);
    }

    #[tokio::test]
    async fn dado_invalido_nao_chama_o_provedor() {
        let banco = Arc::new(BancoIa::default());
        let caso = caso_de_uso(&banco);
        let mut sem_url = entrada(UsuarioId::new(), CHAVE_VALIDA);
        sem_url.provedor = "openai_compatible".to_string();
        let mut provedor_errado = entrada(UsuarioId::new(), CHAVE_VALIDA);
        provedor_errado.provedor = "gemini".to_string();

        let erros = [
            caso.executar(sem_url).await.unwrap_err(),
            caso.executar(provedor_errado).await.unwrap_err(),
            caso.executar(entrada(UsuarioId::new(), "curta"))
                .await
                .unwrap_err(),
        ];

        assert_eq!(
            erros,
            [
                ErroAplicacao::ValidacaoIa(ErroIa::UrlBaseObrigatoria),
                ErroAplicacao::ValidacaoIa(ErroIa::ProvedorDesconhecido),
                ErroAplicacao::ValidacaoIa(ErroIa::ChaveCurta),
            ]
        );
        assert!(banco.testes.lock().unwrap().is_empty());
    }
}
