use application::compartilhado::ResultadoPaginado;
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RespostaPaginada<T> {
    items: Vec<T>,
    page: u32,
    page_size: u32,
    total_items: u64,
    total_pages: u64,
}

impl<T> RespostaPaginada<T> {
    pub fn montar<Item: Into<T>>(resultado: ResultadoPaginado<Item>) -> Self {
        let total_pages = resultado.total_de_paginas();
        let mut items = Vec::new();
        for item in resultado.itens {
            items.push(item.into());
        }
        Self {
            items,
            page: resultado.requisicao.pagina(),
            page_size: resultado.requisicao.tamanho(),
            total_items: resultado.total_de_itens,
            total_pages,
        }
    }
}
