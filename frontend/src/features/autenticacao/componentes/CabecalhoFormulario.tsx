type PropsCabecalhoFormulario = {
    titulo: string;
    apoio: string;
};

export function CabecalhoFormulario({ titulo, apoio }: PropsCabecalhoFormulario) {
    return (
        <header className="flex flex-col gap-2">
            <h1 className="font-display text-pagina font-extrabold text-primary">{titulo}</h1>
            <p className="text-md text-tertiary">{apoio}</p>
        </header>
    );
}
