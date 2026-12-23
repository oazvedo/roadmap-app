/** Recebe AAAA-MM-DD, sem fuso. */
export function formatarData(data: string): string {
    const [ano, mes, dia] = data.split("-").map(Number);
    return new Date(ano, mes - 1, dia).toLocaleDateString("pt-BR", { day: "numeric", month: "long", year: "numeric" });
}
