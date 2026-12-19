import { Link, Outlet, useMatches } from "react-router";
import { JanelaTerminal, MarcaCareerRoadmap } from "@/features/autenticacao";
import { RouteProvider } from "@/providers/router-provider";

const TAMANHO_GRADE_PX = 48;

export type DadosTelaPublica = {
    comentario: string;
    tituloInicio: string;
    tituloDestaque: string;
    apoio: string;
    linkCabecalho: { texto: string; para: string };
};

export function LayoutAutenticacao() {
    const dados = useDadosTelaPublica();

    return (
        <RouteProvider>
            <div className="min-h-dvh bg-secondary" style={estiloGrade}>
                <header className="border-b border-secondary">
                    <div className="mx-auto flex max-w-[1200px] items-center justify-between px-6 py-4 lg:px-12">
                        <MarcaCareerRoadmap />
                        {dados && (
                            <Link
                                to={dados.linkCabecalho.para}
                                className="rounded-lg border border-primary px-4 py-2 text-sm font-semibold text-primary hover:bg-primary_hover"
                            >
                                {dados.linkCabecalho.texto}
                            </Link>
                        )}
                    </div>
                </header>
                <div className="mx-auto grid max-w-[1200px] gap-10 px-6 py-10 lg:grid-cols-2 lg:items-center lg:gap-16 lg:px-12 lg:py-20">
                    {dados && <ColunaHero dados={dados} />}
                    <main className={classeCartao(dados !== undefined)}>
                        <Outlet />
                    </main>
                </div>
            </div>
        </RouteProvider>
    );
}

function classeCartao(temHero: boolean): string {
    const base = "w-full justify-self-center rounded-2xl border border-secondary bg-primary p-6 shadow-lg sm:p-10";

    if (temHero) {
        return `${base} max-w-[420px] lg:justify-self-end`;
    }

    return `${base} max-w-3xl lg:col-span-2`;
}

type PropsColunaHero = {
    dados: DadosTelaPublica;
};

function ColunaHero({ dados }: PropsColunaHero) {
    return (
        <section className="flex flex-col gap-6">
            <p className="font-mono text-sm text-brand-700">{dados.comentario}</p>
            <h1 className="font-display text-[36px] leading-tight font-semibold text-primary lg:text-display-lg">
                {dados.tituloInicio} <span className="text-brand-700">{dados.tituloDestaque}</span>
            </h1>
            <p className="max-w-md text-md text-tertiary">{dados.apoio}</p>
            <div className="hidden lg:block">
                <JanelaTerminal />
            </div>
        </section>
    );
}

function useDadosTelaPublica(): DadosTelaPublica | undefined {
    const rotas = useMatches();
    const rotaComDados = rotas.findLast((rota) => rota.handle !== undefined);

    return rotaComDados?.handle as DadosTelaPublica | undefined;
}

const estiloGrade = {
    backgroundImage: "linear-gradient(rgba(17,17,17,.05) 1px, transparent 1px), linear-gradient(90deg, rgba(17,17,17,.05) 1px, transparent 1px)",
    backgroundSize: `${TAMANHO_GRADE_PX}px ${TAMANHO_GRADE_PX}px`,
};
