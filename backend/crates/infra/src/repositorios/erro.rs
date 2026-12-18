use application::compartilhado::ErroRepositorio;

pub fn converter_erro(erro: sqlx::Error) -> ErroRepositorio {
    if let Some(erro_banco) = erro.as_database_error()
        && erro_banco.is_unique_violation()
    {
        return ErroRepositorio::Conflito;
    }
    ErroRepositorio::Falha(erro.to_string())
}
