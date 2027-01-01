import { useState } from "react";
import { EstadoCarregando } from "@/compartilhado/componentes/EstadoCarregando";
import { EstadoErro } from "@/compartilhado/componentes/EstadoErro";
import { Paginas } from "@/compartilhado/componentes/Paginas";
import { useSkills } from "../hooks/use-skills";
import type { Skill } from "../tipos";
import { CartaoSkill } from "./CartaoSkill";

const GRUPOS: { tipo: Skill["kind"]; titulo: string }[] = [
    { tipo: "hard", titulo: "Técnicas" },
    { tipo: "soft", titulo: "Comportamentais" },
];

type PropsListaSkills = {
    roadmapId: string;
    faseId: string;
};

export function ListaSkills({ roadmapId, faseId }: PropsListaSkills) {
    const [numeroDaPagina, setNumeroDaPagina] = useState(1);
    const { data: pagina, isPending, error, refetch } = useSkills(roadmapId, faseId, numeroDaPagina);

    if (isPending) {
        return <EstadoCarregando mensagem="Carregando as skills..." />;
    }
    if (!pagina) {
        return <EstadoErro titulo="Não foi possível carregar as skills" mensagem={error?.message ?? ""} aoTentarNovamente={() => refetch()} />;
    }
    if (pagina.totalItems === 0) {
        return <p className="rounded-[26px] bg-primary px-7 py-6 text-md text-tertiary">Esta fase não tem skills.</p>;
    }
    return (
        <div className="flex flex-col gap-5">
            {GRUPOS.map((grupo) => (
                <GrupoSkills key={grupo.tipo} titulo={grupo.titulo} skills={pagina.items.filter((skill) => skill.kind === grupo.tipo)} />
            ))}
            <Paginas rotulo="Páginas das skills" pagina={pagina} estaTrocando={false} aoMudarPagina={setNumeroDaPagina} />
        </div>
    );
}

function GrupoSkills({ titulo, skills }: { titulo: string; skills: Skill[] }) {
    if (skills.length === 0) {
        return null;
    }
    return (
        <section aria-label={titulo} className="flex flex-col gap-3">
            <h2 className="px-2 text-md font-semibold text-tertiary">{titulo}</h2>
            <ul className="flex flex-col gap-3">
                {skills.map((skill) => (
                    <li key={skill.id}>
                        <CartaoSkill skill={skill} />
                    </li>
                ))}
            </ul>
        </section>
    );
}
