use aes_gcm::aead::{Aead, Nonce, Payload};
use aes_gcm::{Aes256Gcm, KeyInit};
use application::compartilhado::ErroAplicacao;
use application::ia::portas::CifradorChave;
use domain::compartilhado::UsuarioId;
use domain::ia::{ChaveApi, ChaveCifrada, ProvedorLlm};
use zeroize::Zeroizing;

use crate::configuracao::ChaveMestra;

const TAMANHO_TAG: usize = 16;
const TAMANHO_DEK: usize = 32;

/// Envelope encryption do ADR-0003: a chave de API é cifrada com uma DEK nova e a DEK, com a KEK.
pub struct CifradorChaveAesGcm {
    kek: ChaveMestra,
}

impl CifradorChaveAesGcm {
    pub fn new(kek: ChaveMestra) -> Self {
        Self { kek }
    }
}

impl CifradorChave for CifradorChaveAesGcm {
    fn cifrar(
        &self,
        chave: &ChaveApi,
        usuario_id: UsuarioId,
        provedor: ProvedorLlm,
    ) -> Result<ChaveCifrada, ErroAplicacao> {
        let aad = dados_autenticados(usuario_id, provedor);
        let mut dek = Zeroizing::new([0_u8; TAMANHO_DEK]);
        preencher_aleatorio(dek.as_mut())?;

        let chave_cifrada = selar(dek.as_ref(), chave.expor().as_bytes(), &aad)?;
        let dek_cifrada = selar(self.kek.bytes(), dek.as_ref(), &aad)?;

        Ok(ChaveCifrada {
            texto_cifrado: chave_cifrada.texto,
            iv: chave_cifrada.iv,
            tag: chave_cifrada.tag,
            dek_cifrada: dek_cifrada.texto,
            dek_iv: dek_cifrada.iv,
            dek_tag: dek_cifrada.tag,
            versao_kek: self.kek.versao(),
        })
    }

    fn decifrar(
        &self,
        cifrada: &ChaveCifrada,
        usuario_id: UsuarioId,
        provedor: ProvedorLlm,
    ) -> Result<ChaveApi, ErroAplicacao> {
        if cifrada.versao_kek != self.kek.versao() {
            return Err(falha_de_cifra("versão da KEK diferente da configurada"));
        }
        let aad = dados_autenticados(usuario_id, provedor);

        let dek_cifrada = Selado::new(&cifrada.dek_cifrada, &cifrada.dek_iv, &cifrada.dek_tag);
        let dek = Zeroizing::new(abrir(self.kek.bytes(), &dek_cifrada, &aad)?);
        let chave_cifrada = Selado::new(&cifrada.texto_cifrado, &cifrada.iv, &cifrada.tag);
        let texto = Zeroizing::new(abrir(&dek, &chave_cifrada, &aad)?);

        let texto = std::str::from_utf8(&texto).map_err(|_| falha_de_cifra("chave com texto inválido"))?;
        ChaveApi::new(texto).map_err(|_| falha_de_cifra("chave decifrada inválida"))
    }
}

struct Selado<T> {
    texto: T,
    iv: T,
    tag: T,
}

impl<'a> Selado<&'a [u8]> {
    fn new(texto: &'a [u8], iv: &'a [u8], tag: &'a [u8]) -> Self {
        Self { texto, iv, tag }
    }
}

fn selar(chave: &[u8], mensagem: &[u8], aad: &[u8]) -> Result<Selado<Vec<u8>>, ErroAplicacao> {
    let cifra = criar_cifra(chave)?;
    let mut iv = [0_u8; 12];
    preencher_aleatorio(&mut iv)?;

    let nonce = Nonce::<Aes256Gcm>::from(iv);
    let mut texto = cifra
        .encrypt(&nonce, Payload { msg: mensagem, aad })
        .map_err(|_| falha_de_cifra("falha ao cifrar"))?;
    let tag = texto.split_off(texto.len() - TAMANHO_TAG);

    Ok(Selado {
        texto,
        iv: iv.to_vec(),
        tag,
    })
}

fn abrir(chave: &[u8], selado: &Selado<&[u8]>, aad: &[u8]) -> Result<Vec<u8>, ErroAplicacao> {
    let cifra = criar_cifra(chave)?;
    let iv: [u8; 12] = selado
        .iv
        .try_into()
        .map_err(|_| falha_de_cifra("iv com tamanho inválido"))?;

    let mut texto_e_tag = selado.texto.to_vec();
    texto_e_tag.extend_from_slice(selado.tag);

    cifra
        .decrypt(
            &Nonce::<Aes256Gcm>::from(iv),
            Payload {
                msg: &texto_e_tag,
                aad,
            },
        )
        .map_err(|_| falha_de_cifra("dados adulterados ou chave incorreta"))
}

fn criar_cifra(chave: &[u8]) -> Result<Aes256Gcm, ErroAplicacao> {
    Aes256Gcm::new_from_slice(chave).map_err(|_| falha_de_cifra("chave com tamanho inválido"))
}

fn dados_autenticados(usuario_id: UsuarioId, provedor: ProvedorLlm) -> Vec<u8> {
    format!("{}:{}", usuario_id.para_uuid(), provedor.como_texto()).into_bytes()
}

fn preencher_aleatorio(destino: &mut [u8]) -> Result<(), ErroAplicacao> {
    getrandom::fill(destino).map_err(|erro| falha_de_cifra(&erro.to_string()))
}

/// Nunca inclui chave nem material cifrado na mensagem.
fn falha_de_cifra(motivo: &str) -> ErroAplicacao {
    ErroAplicacao::Inesperado(format!("cifra da chave de IA: {motivo}"))
}

#[cfg(test)]
mod testes {
    use super::*;

    const CHAVE: &str = "sk-ant-api03-FALSAabcdefghij7f3a";

    fn cifrador(versao: i32, byte: u8) -> CifradorChaveAesGcm {
        CifradorChaveAesGcm::new(ChaveMestra::new([byte; 32], versao))
    }

    fn chave() -> ChaveApi {
        ChaveApi::new(CHAVE).unwrap()
    }

    fn cifrar(usuario_id: UsuarioId) -> ChaveCifrada {
        cifrador(1, 7)
            .cifrar(&chave(), usuario_id, ProvedorLlm::Anthropic)
            .unwrap()
    }

    #[test]
    fn cifrar_e_decifrar_devolve_a_chave_original() {
        let usuario_id = UsuarioId::new();
        let cifrada = cifrar(usuario_id);

        let decifrada = cifrador(1, 7).decifrar(&cifrada, usuario_id, ProvedorLlm::Anthropic);

        assert_eq!(decifrada.unwrap().expor(), CHAVE);
    }

    #[test]
    fn ca_rf02_2_o_material_cifrado_nao_contem_a_chave() {
        let cifrada = cifrar(UsuarioId::new());

        let contem = cifrada
            .texto_cifrado
            .windows(CHAVE.len())
            .any(|janela| janela == CHAVE.as_bytes());

        assert!(!contem);
        assert_eq!(cifrada.iv.len(), 12);
        assert_eq!(cifrada.tag.len(), 16);
        assert_eq!(cifrada.versao_kek, 1);
    }

    #[test]
    fn cada_cifragem_usa_dek_e_iv_novos() {
        let usuario_id = UsuarioId::new();

        let (primeira, segunda) = (cifrar(usuario_id), cifrar(usuario_id));

        assert_ne!(primeira.iv, segunda.iv);
        assert_ne!(primeira.dek_cifrada, segunda.dek_cifrada);
        assert_ne!(primeira.texto_cifrado, segunda.texto_cifrado);
    }

    type Adulteracao = (&'static str, fn(&mut ChaveCifrada));

    fn adulteracoes() -> Vec<Adulteracao> {
        vec![
            ("texto cifrado", |c| c.texto_cifrado[0] ^= 1),
            ("tag da chave", |c| c.tag[0] ^= 1),
            ("iv da chave", |c| c.iv[0] ^= 1),
            ("dek cifrada", |c| c.dek_cifrada[0] ^= 1),
            ("tag da dek", |c| c.dek_tag[0] ^= 1),
            ("iv da dek", |c| c.dek_iv[0] ^= 1),
        ]
    }

    #[test]
    fn ca_rf02_2_alterar_1_byte_de_qualquer_parte_faz_a_decifragem_falhar() {
        let usuario_id = UsuarioId::new();

        for (parte, adulterar) in adulteracoes() {
            let mut cifrada = cifrar(usuario_id);
            adulterar(&mut cifrada);

            let resultado = cifrador(1, 7).decifrar(&cifrada, usuario_id, ProvedorLlm::Anthropic);

            assert!(resultado.is_err(), "alterar {parte} deveria falhar");
        }
    }

    #[test]
    fn ca_rf02_2_nao_decifra_para_outro_usuario_nem_outro_provedor() {
        let cifrada = cifrar(UsuarioId::new());

        let outro_usuario = cifrador(1, 7).decifrar(&cifrada, UsuarioId::new(), ProvedorLlm::Anthropic);

        assert!(outro_usuario.is_err());
    }

    #[test]
    fn nao_decifra_para_outro_provedor() {
        let usuario_id = UsuarioId::new();
        let cifrada = cifrar(usuario_id);

        let outro_provedor = cifrador(1, 7).decifrar(&cifrada, usuario_id, ProvedorLlm::Openai);

        assert!(outro_provedor.is_err());
    }

    #[test]
    fn recusa_kek_diferente_ou_de_outra_versao() {
        let usuario_id = UsuarioId::new();
        let cifrada = cifrar(usuario_id);

        let outra_kek = cifrador(1, 9).decifrar(&cifrada, usuario_id, ProvedorLlm::Anthropic);
        let outra_versao = cifrador(2, 7).decifrar(&cifrada, usuario_id, ProvedorLlm::Anthropic);

        assert!(outra_kek.is_err());
        assert!(outra_versao.is_err());
    }

    #[test]
    fn mensagem_de_erro_nao_revela_a_chave() {
        let usuario_id = UsuarioId::new();
        let mut cifrada = cifrar(usuario_id);
        cifrada.tag[0] ^= 1;

        let erro = cifrador(1, 7)
            .decifrar(&cifrada, usuario_id, ProvedorLlm::Anthropic)
            .unwrap_err();

        assert!(!erro.to_string().contains("FALSA"));
    }
}
