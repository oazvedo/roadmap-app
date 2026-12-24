use super::StatusTarefa;
use super::fase::{MAXIMO_TAREFAS, MAXIMO_TITULO_TAREFA};

const MAXIMO_TEXTO_DE_ORIGEM: usize = 500;

/// Tarefa criada a partir de um conselho da IA: sempre opcional (RF-04).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TarefaDeConselho {
    pub titulo: String,
    pub descricao: Option<String>,
    pub texto_de_origem: String,
}

impl TarefaDeConselho {
    pub fn da_sugestao(sugestao: &str) -> Self {
        let mut titulo = sugestao.to_string();
        let mut descricao = None;
        if sugestao.chars().count() > MAXIMO_TITULO_TAREFA {
            titulo = cortar(sugestao, MAXIMO_TITULO_TAREFA - 1);
            titulo.push('…');
            descricao = Some(sugestao.to_string());
        }
        Self {
            titulo,
            descricao,
            texto_de_origem: texto_de_origem(sugestao),
        }
    }
}

/// O que se guarda da sugestão para reconhecê-la depois.
pub fn texto_de_origem(sugestao: &str) -> String {
    cortar(sugestao, MAXIMO_TEXTO_DE_ORIGEM)
}

pub fn cabe_mais_uma_tarefa(tarefas_na_fase: usize) -> bool {
    tarefas_na_fase < MAXIMO_TAREFAS
}

/// "Desfazer" só enquanto ninguém trabalhou na tarefa (RF-04).
pub fn pode_desfazer(status: StatusTarefa, tem_notas: bool) -> bool {
    status == StatusTarefa::Todo && !tem_notas
}

fn cortar(texto: &str, caracteres: usize) -> String {
    texto.chars().take(caracteres).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sugestao_curta_vira_o_titulo_sem_descricao() {
        let tarefa = TarefaDeConselho::da_sugestao(&"é".repeat(200));

        assert_eq!(tarefa.titulo, "é".repeat(200));
        assert_eq!(tarefa.descricao, None);
    }

    #[test]
    fn sugestao_longa_tem_o_titulo_cortado_e_o_texto_na_descricao() {
        let sugestao = "é".repeat(501);

        let tarefa = TarefaDeConselho::da_sugestao(&sugestao);

        assert_eq!(tarefa.titulo, format!("{}…", "é".repeat(199)));
        assert_eq!(tarefa.descricao, Some(sugestao));
        assert_eq!(tarefa.texto_de_origem, "é".repeat(500));
    }

    #[test]
    fn so_desfaz_tarefa_a_fazer_e_sem_notas() {
        assert!(pode_desfazer(StatusTarefa::Todo, false));
        assert!(!pode_desfazer(StatusTarefa::Todo, true));
        for status in [
            StatusTarefa::InProgress,
            StatusTarefa::Done,
            StatusTarefa::Skipped,
        ] {
            assert!(!pode_desfazer(status, false), "{status:?}");
        }
    }

    #[test]
    fn a_fase_aceita_ate_quinze_tarefas() {
        assert!(cabe_mais_uma_tarefa(14));
        assert!(!cabe_mais_uma_tarefa(15));
    }
}
