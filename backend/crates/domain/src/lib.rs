//! Camada de domínio: entidades, value objects e regras de negócio puras.
//! Não depende de banco, HTTP nem de nenhum outro crate do projeto (docs/07 §4.1).

pub mod bloqueios;
pub mod compartilhado;
pub mod ia;
pub mod notas;
pub mod roadmaps;
pub mod sessoes;
pub mod skills;
pub mod usuarios;
