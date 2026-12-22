//! EVAL-01 (ADR-0007). Como rodar: evals/README.md.
#![allow(clippy::unwrap_used, clippy::panic)]
// O relatório e o teste que chama a API entram no próximo PR.
#![allow(dead_code)]

mod caso;
mod execucao;
mod juiz;

use time::OffsetDateTime;

use caso::{Caso, ler_casos};

#[test]
fn golden_tem_quinze_casos_validos_e_distintos() {
    let casos: Vec<Caso> = ler_casos();
    let hoje = OffsetDateTime::now_utc().date();
    let mut ids = std::collections::HashSet::new();
    let mut injecoes = 0;
    for caso in &casos {
        caso.pedido.validar(hoje).unwrap();
        assert!(ids.insert(&caso.id), "{} repetido", caso.id);
        injecoes += usize::from(caso.injecao);
    }
    assert!(casos.len() >= 15);
    assert!(injecoes >= 3);
}
