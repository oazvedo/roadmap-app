type PropsCabecalhoPagina = {
    titulo: string;
    apoio?: string;
};

export function CabecalhoPagina({ titulo, apoio }: PropsCabecalhoPagina) {
    return (
        <header className="flex flex-col gap-1 px-2 pt-3 pb-1">
            <h1 className="font-display text-pagina font-extrabold text-primary">{titulo}</h1>
            {apoio && <p className="max-w-[680px] text-md text-tertiary">{apoio}</p>}
        </header>
    );
}
