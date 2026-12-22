use std::collections::HashSet;
use std::sync::{Arc, Mutex, MutexGuard};

use domain::compartilhado::UsuarioId;

/// Uma geração por vez por pessoa (RNF-05). Em memória: vale para uma instância só.
#[derive(Clone, Default)]
pub struct GeracoesEmAndamento {
    pessoas: Arc<Mutex<HashSet<UsuarioId>>>,
}

/// Libera a pessoa ao ser descartada, inclusive quando a requisição é cancelada.
pub struct VagaDeGeracao {
    geracoes: GeracoesEmAndamento,
    usuario_id: UsuarioId,
}

impl GeracoesEmAndamento {
    pub fn ocupar(&self, usuario_id: UsuarioId) -> Option<VagaDeGeracao> {
        if !self.travar().insert(usuario_id) {
            return None;
        }
        Some(VagaDeGeracao {
            geracoes: self.clone(),
            usuario_id,
        })
    }

    fn travar(&self) -> MutexGuard<'_, HashSet<UsuarioId>> {
        match self.pessoas.lock() {
            Ok(pessoas) => pessoas,
            Err(envenenado) => envenenado.into_inner(),
        }
    }
}

impl Drop for VagaDeGeracao {
    fn drop(&mut self) {
        self.geracoes.travar().remove(&self.usuario_id);
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn a_vaga_e_por_pessoa_e_volta_ao_ser_descartada() {
        let geracoes = GeracoesEmAndamento::default();
        let (ana, bia) = (UsuarioId::new(), UsuarioId::new());

        let vaga = geracoes.ocupar(ana);

        assert!(vaga.is_some());
        assert!(geracoes.ocupar(ana).is_none());
        assert!(geracoes.ocupar(bia).is_some());
        drop(vaga);
        assert!(geracoes.ocupar(ana).is_some());
    }
}
