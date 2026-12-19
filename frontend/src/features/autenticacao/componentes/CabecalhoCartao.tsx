type PropsCabecalhoCartao = {
    titulo: string;
};

export function CabecalhoCartao({ titulo }: PropsCabecalhoCartao) {
    return <h2 className="font-display text-display-xs font-semibold text-primary">{titulo}</h2>;
}
