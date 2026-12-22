import { CabecalhoPagina } from "@/compartilhado/componentes/CabecalhoPagina";
import { Cartao } from "@/compartilhado/componentes/Cartao";
import { Recolhivel } from "@/compartilhado/componentes/Recolhivel";
import { ConteudoChaveIa } from "../componentes/ConteudoChaveIa";

const COMO_E_PROTEGIDA = [
    "Criptografada antes de ir para o banco.",
    "Depois de salva, aparece só com o começo e os 4 últimos caracteres.",
    "Fica fora de logs, erros e exportações.",
    "Ao trocar, a antiga deixa de valer na hora.",
];

export function PaginaChaveIa() {
    return (
        <div className="flex flex-col gap-5">
            <CabecalhoPagina
                titulo="Chave de IA"
                apoio="O app usa a sua própria chave para as funções de IA. O custo de cada chamada fica na sua conta do provedor."
            />
            <ConteudoChaveIa />
            <Cartao>
                <Recolhivel titulo="Como a chave é protegida">
                    <ul className="flex flex-col gap-3.5">
                        {COMO_E_PROTEGIDA.map((frase) => (
                            <li key={frase} className="flex gap-3 text-md text-primary">
                                <span aria-hidden="true" className="mt-2 size-2 shrink-0 rounded-full bg-brand-solid" />
                                {frase}
                            </li>
                        ))}
                    </ul>
                </Recolhivel>
            </Cartao>
        </div>
    );
}
