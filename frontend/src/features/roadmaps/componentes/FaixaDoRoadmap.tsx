import { Button } from "@/components/base/buttons/button";
import { resumirAndamento } from "../andamento";
import { resumirCargo } from "../cargo";
import type { Roadmap } from "../tipos";
import { LinhaDeFases } from "./LinhaDeFases";

type PropsFaixaDoRoadmap = {
    roadmap: Roadmap;
};

export function FaixaDoRoadmap({ roadmap }: PropsFaixaDoRoadmap) {
    return (
        <section className="flex flex-wrap items-center gap-x-10 gap-y-6 rounded-[34px] bg-noite px-7 py-8 text-white sm:px-10">
            <div className="flex flex-1 basis-[260px] flex-col items-start gap-2.5">
                <h1 className="font-display text-pagina font-extrabold wrap-anywhere">
                    {resumirCargo(roadmap.currentRole)} para {resumirCargo(roadmap.targetRole)}
                </h1>
                <p className="text-md text-texto-noite">{resumirAndamento(roadmap)}</p>
                <Button color="noite" size="md" href="/roadmap/novo" className="mt-2.5">
                    Criar outro roadmap
                </Button>
            </div>
            <div className="hidden min-w-0 flex-1 basis-[360px] sm:block">
                <LinhaDeFases fases={roadmap.phases} />
            </div>
        </section>
    );
}
