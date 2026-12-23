/** AAAA-MM-DD no fuso da pessoa: `toISOString` daria o dia em UTC. */
export function dataLocal(momento: Date): string {
    const mes = String(momento.getMonth() + 1).padStart(2, "0");
    const dia = String(momento.getDate()).padStart(2, "0");
    return `${momento.getFullYear()}-${mes}-${dia}`;
}

export { formatarData } from "@/compartilhado/utils/datas";
