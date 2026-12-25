use uuid::Uuid;

const MAXIMO_DE_BLOQUEIOS: usize = 5;
const MAXIMO_DE_SUGESTOES: usize = 3;
const DIAS_PARA_TAREFA_PARADA: i64 = 7;
const TAMANHO_DO_RESUMO: usize = 500;
/// A sugestão pode virar título de tarefa, que tem este limite no banco.
const TAMANHO_DA_SUGESTAO: usize = 200;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severidade {
    Low,
    Medium,
    High,
}

impl Severidade {
    pub fn como_texto(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Origem {
    Tarefa(Uuid),
    Skill(Uuid),
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ErroDeteccao {
    #[error("há uma referência a tarefa, skill ou nota que não foi enviada")]
    ReferenciaDesconhecida,
    #[error("use no máximo 5 bloqueios")]
    BloqueiosDemais,
    #[error("há dois bloqueios para a mesma tarefa ou skill")]
    OrigemRepetida,
    #[error("o resumo precisa ter de 1 a 500 caracteres")]
    ResumoInvalido,
    #[error("cada bloqueio precisa de 1 a 3 próximos passos, com até 200 caracteres cada")]
    SugestoesInvalidas,
    #[error("só a tarefa parada há 7 dias ou mais pode ficar sem nota de evidência")]
    SemEvidencia,
}

pub fn tarefa_parada(dias_sem_avanco: Option<i64>) -> bool {
    dias_sem_avanco.is_some_and(|dias| dias >= DIAS_PARA_TAREFA_PARADA)
}

/// O que a IA apontou, ainda não conferido.
pub struct DadosBloqueio {
    pub origem: Origem,
    pub origem_parada: bool,
    pub severidade: Severidade,
    pub resumo: String,
    pub notas: Vec<Uuid>,
    pub sugestoes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BloqueioDetectado {
    pub origem: Origem,
    pub severidade: Severidade,
    pub resumo: String,
    pub notas: Vec<Uuid>,
    pub sugestoes: Vec<String>,
}

pub fn conferir_deteccao(dados: Vec<DadosBloqueio>) -> Result<Vec<BloqueioDetectado>, ErroDeteccao> {
    if dados.len() > MAXIMO_DE_BLOQUEIOS {
        return Err(ErroDeteccao::BloqueiosDemais);
    }
    let mut bloqueios: Vec<BloqueioDetectado> = Vec::new();
    for dados in dados {
        if bloqueios.iter().any(|outro| outro.origem == dados.origem) {
            return Err(ErroDeteccao::OrigemRepetida);
        }
        bloqueios.push(conferir_bloqueio(dados)?);
    }
    Ok(bloqueios)
}

fn conferir_bloqueio(dados: DadosBloqueio) -> Result<BloqueioDetectado, ErroDeteccao> {
    let Some(resumo) = aparar(&dados.resumo, TAMANHO_DO_RESUMO) else {
        return Err(ErroDeteccao::ResumoInvalido);
    };
    if dados.sugestoes.is_empty() || dados.sugestoes.len() > MAXIMO_DE_SUGESTOES {
        return Err(ErroDeteccao::SugestoesInvalidas);
    }
    let mut sugestoes = Vec::new();
    for sugestao in &dados.sugestoes {
        let Some(sugestao) = aparar(sugestao, TAMANHO_DA_SUGESTAO) else {
            return Err(ErroDeteccao::SugestoesInvalidas);
        };
        sugestoes.push(sugestao);
    }
    let mut notas = Vec::new();
    for nota in dados.notas {
        if !notas.contains(&nota) {
            notas.push(nota);
        }
    }
    if notas.is_empty() && !dados.origem_parada {
        return Err(ErroDeteccao::SemEvidencia);
    }
    Ok(BloqueioDetectado {
        origem: dados.origem,
        severidade: dados.severidade,
        resumo,
        notas,
        sugestoes,
    })
}

fn aparar(texto: &str, maximo: usize) -> Option<String> {
    let texto = texto.trim();
    if texto.is_empty() || texto.chars().count() > maximo {
        return None;
    }
    Some(texto.to_string())
}

#[cfg(test)]
mod testes {
    use super::*;

    fn dados() -> DadosBloqueio {
        DadosBloqueio {
            origem: Origem::Tarefa(Uuid::new_v4()),
            origem_parada: false,
            severidade: Severidade::High,
            resumo: " Travou no feedback ".to_string(),
            notas: vec![Uuid::nil(), Uuid::nil()],
            sugestoes: vec![" Pedir ajuda ".to_string()],
        }
    }

    fn erro(dados: Vec<DadosBloqueio>) -> Option<ErroDeteccao> {
        conferir_deteccao(dados).err()
    }

    #[test]
    fn apara_os_textos_e_nao_repete_a_nota() {
        let bloqueios = conferir_deteccao(vec![dados()]).unwrap();

        assert_eq!(bloqueios[0].resumo, "Travou no feedback");
        assert_eq!(bloqueios[0].sugestoes, ["Pedir ajuda"]);
        assert_eq!(bloqueios[0].notas, [Uuid::nil()]);
    }

    #[test]
    fn so_a_tarefa_parada_dispensa_evidencia() {
        let sem_nota = |origem_parada| DadosBloqueio {
            notas: Vec::new(),
            origem_parada,
            ..dados()
        };

        assert_eq!(erro(vec![sem_nota(false)]), Some(ErroDeteccao::SemEvidencia));
        assert_eq!(erro(vec![sem_nota(true)]), None);
        assert!(tarefa_parada(Some(7)));
        assert!(!tarefa_parada(Some(6)));
        assert!(!tarefa_parada(None));
    }

    #[test]
    fn recusa_mais_de_5_e_duas_vezes_a_mesma_origem() {
        let cinco: Vec<_> = (0..5).map(|_| dados()).collect();
        let seis: Vec<_> = (0..6).map(|_| dados()).collect();
        let origem = Origem::Skill(Uuid::new_v4());
        let repetidos = vec![
            DadosBloqueio { origem, ..dados() },
            DadosBloqueio { origem, ..dados() },
        ];

        assert_eq!(erro(cinco), None);
        assert_eq!(erro(seis), Some(ErroDeteccao::BloqueiosDemais));
        assert_eq!(erro(repetidos), Some(ErroDeteccao::OrigemRepetida));
    }

    #[test]
    fn recusa_resumo_e_sugestoes_fora_do_limite() {
        for resumo in [" ".to_string(), "a".repeat(501)] {
            let invalido = DadosBloqueio { resumo, ..dados() };
            assert_eq!(erro(vec![invalido]), Some(ErroDeteccao::ResumoInvalido));
        }
        for sugestoes in [
            Vec::new(),
            vec!["a".to_string(); 4],
            vec![" ".to_string()],
            vec!["a".repeat(201)],
        ] {
            let invalido = DadosBloqueio { sugestoes, ..dados() };
            assert_eq!(erro(vec![invalido]), Some(ErroDeteccao::SugestoesInvalidas));
        }
    }
}
