use time::{Date, OffsetDateTime, UtcOffset};
use uuid::Uuid;

use super::{ConteudoNota, ErroNota};
use crate::compartilhado::UsuarioId;
use crate::roadmaps::TarefaId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NotaId(Uuid);

impl NotaId {
    pub fn para_uuid(self) -> Uuid {
        self.0
    }
}

impl From<Uuid> for NotaId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

#[derive(Debug, Clone)]
pub struct Nota {
    id: NotaId,
    usuario_id: UsuarioId,
    conteudo: ConteudoNota,
    data: Date,
    criada_em: OffsetDateTime,
    atualizada_em: OffsetDateTime,
    tarefas: Vec<TarefaId>,
}

impl Nota {
    pub fn nova(
        usuario_id: UsuarioId,
        conteudo: ConteudoNota,
        data: Date,
        agora: OffsetDateTime,
    ) -> Result<Self, ErroNota> {
        recusar_data_no_futuro(data, agora)?;
        let id = NotaId(Uuid::new_v4());
        Ok(Self::restaurar(id, usuario_id, conteudo, data, agora))
    }

    /// Nota já gravada, sem as tarefas e sem repetir a validação da data.
    pub fn restaurar(
        id: NotaId,
        usuario_id: UsuarioId,
        conteudo: ConteudoNota,
        data: Date,
        criada_em: OffsetDateTime,
    ) -> Self {
        Self {
            id,
            usuario_id,
            conteudo,
            data,
            criada_em,
            atualizada_em: criada_em,
            tarefas: Vec::new(),
        }
    }

    pub fn editar(
        &mut self,
        conteudo: ConteudoNota,
        data: Date,
        tarefas: &[TarefaId],
        agora: OffsetDateTime,
    ) -> Result<(), ErroNota> {
        recusar_data_no_futuro(data, agora)?;
        self.conteudo = conteudo;
        self.data = data;
        self.atualizada_em = agora;
        self.tarefas.clear();
        self.ligar_tarefas(tarefas);
        Ok(())
    }

    pub fn ligar_tarefas(&mut self, tarefas: &[TarefaId]) {
        for tarefa in tarefas {
            if !self.tarefas.contains(tarefa) {
                self.tarefas.push(*tarefa);
            }
        }
    }

    pub fn tarefas(&self) -> &[TarefaId] {
        &self.tarefas
    }

    pub fn id(&self) -> NotaId {
        self.id
    }

    pub fn usuario_id(&self) -> UsuarioId {
        self.usuario_id
    }

    pub fn conteudo(&self) -> &str {
        self.conteudo.como_texto()
    }

    pub fn data(&self) -> Date {
        self.data
    }

    pub fn criada_em(&self) -> OffsetDateTime {
        self.criada_em
    }

    pub fn atualizada_em(&self) -> OffsetDateTime {
        self.atualizada_em
    }
}

fn recusar_data_no_futuro(data: Date, agora: OffsetDateTime) -> Result<(), ErroNota> {
    // O cliente pode estar até 14 h à frente de UTC: o "hoje" dele pode ser o nosso amanhã.
    let amanha_em_utc = agora.to_offset(UtcOffset::UTC).date().next_day();
    if amanha_em_utc.is_some_and(|amanha| data > amanha) {
        return Err(ErroNota::DataNoFuturo);
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;
    use time::macros::datetime;

    fn criar(data: Date, agora: OffsetDateTime) -> Result<Nota, ErroNota> {
        Nota::nova(UsuarioId::new(), ConteudoNota::new("nota")?, data, agora)
    }

    #[test]
    fn a_data_vai_ate_amanha_em_utc() {
        let agora = datetime!(2026-12-22 23:00 UTC);
        let hoje = agora.date();

        for dias in [-400, 0, 1] {
            assert!(criar(hoje + time::Duration::days(dias), agora).is_ok(), "{dias}");
        }
        let depois_de_amanha = hoje + time::Duration::days(2);
        assert_eq!(
            criar(depois_de_amanha, agora).unwrap_err(),
            ErroNota::DataNoFuturo
        );
    }

    #[test]
    fn ca_05_2_liga_cada_tarefa_uma_vez_na_ordem_pedida() {
        let agora = datetime!(2026-12-22 12:00 UTC);
        let mut nota = criar(agora.date(), agora).unwrap();
        let primeira = TarefaId::from(Uuid::new_v4());
        let segunda = TarefaId::from(Uuid::new_v4());

        nota.ligar_tarefas(&[segunda, primeira, segunda]);

        assert_eq!(nota.tarefas(), [segunda, primeira]);
    }

    #[test]
    fn o_limite_da_data_ignora_o_fuso_do_relogio() {
        let agora = datetime!(2026-12-23 01:00 +14);

        let data = agora.date() + time::Duration::days(1);

        assert_eq!(criar(data, agora).unwrap_err(), ErroNota::DataNoFuturo);
    }

    fn antiga(tarefa: TarefaId) -> Nota {
        let criada_em = datetime!(2026-12-10 12:00 UTC);
        let conteudo = ConteudoNota::new("antes").unwrap();
        let id = NotaId::from(Uuid::new_v4());
        let mut nota = Nota::restaurar(id, UsuarioId::new(), conteudo, criada_em.date(), criada_em);
        nota.ligar_tarefas(&[tarefa]);
        nota
    }

    #[test]
    fn editar_troca_o_texto_a_data_e_as_tarefas_e_marca_a_edicao() {
        let mut nota = antiga(TarefaId::from(Uuid::new_v4()));
        let (id, criada_em) = (nota.id(), nota.criada_em());
        let nova = TarefaId::from(Uuid::new_v4());
        let agora = datetime!(2026-12-22 12:00 UTC);
        let conteudo = ConteudoNota::new("depois").unwrap();

        nota.editar(conteudo, agora.date(), &[nova, nova], agora).unwrap();

        assert_eq!((nota.conteudo(), nota.data()), ("depois", agora.date()));
        assert_eq!(nota.tarefas(), [nova]);
        assert_eq!((nota.id(), nota.criada_em()), (id, criada_em));
        assert_eq!(nota.atualizada_em(), agora);
    }

    #[test]
    fn editar_para_o_futuro_e_recusado_sem_mudar_a_nota() {
        let tarefa = TarefaId::from(Uuid::new_v4());
        let mut nota = antiga(tarefa);
        let agora = datetime!(2026-12-22 12:00 UTC);
        let depois_de_amanha = agora.date() + time::Duration::days(2);
        let conteudo = ConteudoNota::new("depois").unwrap();

        let resultado = nota.editar(conteudo, depois_de_amanha, &[], agora);

        assert_eq!(resultado, Err(ErroNota::DataNoFuturo));
        assert_eq!(nota.conteudo(), "antes");
        assert_eq!(nota.tarefas(), [tarefa]);
        assert_eq!(nota.atualizada_em(), nota.criada_em());
    }
}
