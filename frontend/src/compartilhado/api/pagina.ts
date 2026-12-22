/** Resposta padrão das listagens (docs/10 §5). */
export type Pagina<Item> = {
    items: Item[];
    page: number;
    pageSize: number;
    totalItems: number;
    totalPages: number;
};
