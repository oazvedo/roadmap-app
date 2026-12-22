import { Outlet, useLocation, useMatches } from "react-router";
import { LinhaEmDegraus, MarcaCareerRoadmap } from "@/features/autenticacao";
import { RouteProvider } from "@/providers/router-provider";
import { useMovimento } from "../movimento/movimento-de-tela";

export type DadosTelaPublica = {
    tituloDaFaixa: string;
    jaComecou: boolean;
};

export function LayoutAutenticacao() {
    const dados = useDadosTelaPublica();
    const entrando = useMovimento() === "entrada";

    return (
        <RouteProvider>
            {dados ? (
                <DuasMetades dados={dados} />
            ) : (
                <div data-movimento={entrando ? "entrada" : undefined} className="flex min-h-dvh flex-col items-center gap-8 bg-secondary px-5 py-10">
                    <MarcaCareerRoadmap />
                    <main className="w-full max-w-3xl rounded-[26px] bg-primary p-7 sm:p-10">
                        <Outlet />
                    </main>
                </div>
            )}
        </RouteProvider>
    );
}

type PropsDuasMetades = {
    dados: DadosTelaPublica;
};

function DuasMetades({ dados }: PropsDuasMetades) {
    const { pathname } = useLocation();
    const movimento = useMovimento();
    const entrando = movimento === "entrada";

    return (
        <div data-movimento={entrando ? movimento : undefined} className="flex min-h-dvh flex-col bg-secondary p-3 min-[960px]:flex-row min-[960px]:p-5">
            <section className="flex flex-col justify-between overflow-hidden rounded-[34px] bg-noite text-white min-[960px]:flex-[1.5] min-[960px]:rounded-[38px]">
                <div className="flex flex-col gap-6 px-7 py-7 min-[960px]:gap-10 min-[960px]:px-11 min-[960px]:pt-9.5 min-[960px]:pb-0">
                    <MarcaCareerRoadmap sobreNoite />
                    <p className="max-w-[520px] font-display text-pagina font-extrabold text-balance min-[960px]:text-faixa">{dados.tituloDaFaixa}</p>
                </div>
                <div className="hidden min-[960px]:-mt-22 min-[960px]:block">
                    <LinhaEmDegraus jaComecou={dados.jaComecou} />
                </div>
            </section>
            <main className="flex flex-1 items-start justify-center overflow-x-clip px-4 py-8 min-[960px]:items-center min-[960px]:p-8">
                <div key={pathname} data-movimento={entrando ? undefined : movimento} className="w-full min-[960px]:max-w-[360px]">
                    <Outlet />
                </div>
            </main>
        </div>
    );
}

function useDadosTelaPublica(): DadosTelaPublica | undefined {
    const rotas = useMatches();
    const rotaComDados = rotas.findLast((rota) => rota.handle !== undefined);

    return rotaComDados?.handle as DadosTelaPublica | undefined;
}
